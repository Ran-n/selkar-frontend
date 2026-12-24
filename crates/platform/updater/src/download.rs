/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:25.558026
+ Revised: 	2026/12/24 17:23:33.072381
*/

//! The verified download: the signed statement is checked before one byte of the program is
//! requested, and the bytes are checked against both the checksum and the signature after.

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use selkar_network::{HttpClient, HttpError};
use tempfile::NamedTempFile;
use thiserror::Error;

use crate::check::Offer;
use crate::signature::hashes::{CHUNK_SIZE, Digests, parse_checksum_line};
use crate::signature::minisign::{MinisignSignature, accept_file, accept_statement, parse, statement};
use crate::signature::{PublicKey, SignatureError};
use crate::source::SMALL_FILE_LIMIT;

mod stream;

use stream::stream;

const LOG: &str = "selkar::update";

/// When a download is given up.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// The largest download accepted, in bytes.
    pub max_bytes: u64,
    /// No data for this long.
    pub stall: Duration,
    /// The longest a whole download may take.
    pub total: Duration,
    /// The size of each read from the network, in bytes.
    pub chunk: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_bytes: 200 * 1024 * 1024,
            stall: Duration::from_mins(1),
            total: Duration::from_mins(30),
            chunk: CHUNK_SIZE,
        }
    }
}

/// Sent once per whole percent, or per MiB when the size is unknown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Progress {
    /// The share of the download received, as a whole percent.
    Percent(u8),
    /// The bytes received so far, when the size is unknown.
    Bytes(u64),
}

/// Why a download was given up.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DownloadError {
    /// A request for the checksum, the signature or the program failed.
    #[error("{0}")]
    Http(#[from] HttpError),
    /// The `.b3` file did not hold a checksum line.
    #[error("the checksum file isn't readable")]
    BadChecksumFile,
    /// The signed statement or the file's signature did not verify.
    #[error("{0}")]
    Signature(#[from] SignatureError),
    /// The downloaded bytes did not hash to the checksum the statement signs.
    #[error("the download didn't match its checksum")]
    ChecksumMismatch,
    /// The download passed its size limit.
    #[error("the download is larger than allowed")]
    TooLarge,
    /// No data arrived for longer than the stall limit.
    #[error("the download stalled")]
    Stalled,
    /// The download passed its total time limit.
    #[error("the download took too long")]
    TookTooLong,
    /// The body ended early, or its connection broke off.
    #[error("the download didn't arrive whole")]
    Truncated,
    /// The user cancelled the download.
    #[error("the download was cancelled")]
    Cancelled,
    /// The reader thread could not start, or stopped before the body ended.
    #[error("the download stopped unexpectedly")]
    Interrupted,
    /// The file could not be written or flushed; the message says why.
    #[error("the download couldn't be saved: {0}")]
    Disk(String),
}

impl DownloadError {
    /// Whether the forge failed to send its files, so another one may do better. A file that came and was refused, a full
    /// disk and a cancel are not that.
    fn is_the_forges(&self) -> bool {
        matches!(
            self,
            Self::Http(_) | Self::BadChecksumFile | Self::Stalled | Self::TookTooLong | Self::Truncated
        )
    }
}

/// A downloaded program whose checksum and signature both held. The file is deleted when this
/// is dropped without being installed.
pub struct VerifiedFile {
    pub(crate) file: NamedTempFile,
    /// The BLAKE3 hash the signed statement gave, lowercase hex; the copy in place is checked against it.
    pub(crate) blake3: String,
    /// The `.minisig` text as downloaded; the administrator's copy re-checks it beside the download.
    pub(crate) signature: String,
    pub(crate) version: semver::Version,
    /// The release's page, where it can be downloaded by hand.
    pub(crate) page: String,
}

impl VerifiedFile {
    /// The path of the downloaded file, inside its temporary folder.
    #[must_use]
    pub fn path(&self) -> &Path {
        self.file.path()
    }

    /// The BLAKE3 hash of the verified bytes, as lowercase hex.
    #[must_use]
    pub fn blake3(&self) -> &str {
        &self.blake3
    }

    /// The `.minisig` text the download was checked against.
    #[must_use]
    pub fn signature(&self) -> &str {
        &self.signature
    }
}

/// What to download, from where, checked against which keys, and into which folder.
#[derive(Clone, Copy)]
pub struct DownloadJob<'a> {
    /// The client that fetches the checksum, the signature and the program.
    pub http: &'a dyn HttpClient,
    /// The release offer being downloaded.
    pub offer: &'a Offer,
    /// The keys the statement may be signed with.
    pub keys: &'a [PublicKey],
    /// The folder the download is written into.
    pub folder: &'a Path,
}

/// What may stop a transfer: its limits, and the user's Cancel.
#[derive(Clone, Copy)]
pub struct Watch<'a> {
    /// The limits the transfer must respect.
    pub limits: Limits,
    /// Set by the user's Cancel to stop the transfer.
    pub cancel: &'a AtomicBool,
}

/// Fetches, checks and streams the offered program into the job's folder; from the offer's spare forge when the first
/// one fails to send it.
///
/// # Errors
/// [`DownloadError`] when the statement cannot be verified, the transfer stops or fails a limit, or
/// the bytes fail their checksum or signature.
pub fn download(
    job: DownloadJob<'_>,
    watch: Watch<'_>,
    progress: &mut dyn FnMut(Progress),
) -> Result<VerifiedFile, DownloadError> {
    let first = download_from(job, watch, progress);
    let (Err(error), Some(spare)) = (&first, &job.offer.spare) else {
        return first;
    };
    if !error.is_the_forges() {
        return first;
    }
    tracing::warn!(target: LOG, %error, "asking the other forge for the files");
    download_from(DownloadJob { offer: spare, ..job }, watch, progress)
}

fn download_from(
    job: DownloadJob<'_>,
    watch: Watch<'_>,
    progress: &mut dyn FnMut(Progress),
) -> Result<VerifiedFile, DownloadError> {
    let checked = verify_statement(job.http, job.offer, job.keys)?;
    let version = &job.offer.release.version;
    tracing::info!(target: LOG, %version, "download started");
    let result = stream(job, watch, progress).and_then(|(file, digests)| seal(file, &digests, &checked, job.offer));
    log_outcome(&result, version);
    result
}

/// Step 3: the streamed bytes must hash to the statement's BLAKE3 and carry the signature over
/// their BLAKE2b-512. Either failing refuses the file, which is then deleted with the temporary file.
fn seal(
    file: NamedTempFile,
    digests: &Digests,
    checked: &Checked,
    offer: &Offer,
) -> Result<VerifiedFile, DownloadError> {
    if digests.blake3_hex() != checked.hash {
        return Err(DownloadError::ChecksumMismatch);
    }
    accept_file(&checked.signature, &checked.key, &digests.blake2b)?;
    Ok(VerifiedFile {
        file,
        blake3: digests.blake3_hex(),
        signature: checked.text.clone(),
        version: offer.release.version.clone(),
        page: offer.release.page.clone(),
    })
}

/// Logs how the download ended, at the level its outcome deserves.
fn log_outcome(result: &Result<VerifiedFile, DownloadError>, version: &semver::Version) {
    match result {
        Ok(_) => tracing::info!(target: LOG, %version, "download verified"),
        Err(DownloadError::Cancelled) => tracing::info!(target: LOG, %version, "download cancelled"),
        Err(error @ (DownloadError::ChecksumMismatch | DownloadError::Signature(_))) => {
            tracing::error!(target: LOG, %version, %error, "download refused");
        }
        Err(error) => tracing::warn!(target: LOG, %version, %error, "download failed"),
    }
}

/// What step 1 established: the hash the statement signs, the parsed signature and its key, and
/// the raw `.minisig` text.
struct Checked {
    hash: String,
    signature: MinisignSignature,
    key: PublicKey,
    text: String,
}

/// Step 1: the `.b3` and `.minisig`, and the signed statement for this version, name and hash.
fn verify_statement(http: &dyn HttpClient, offer: &Offer, keys: &[PublicKey]) -> Result<Checked, DownloadError> {
    let checksum = http.fetch(&offer.checksum.url, "text/plain", SMALL_FILE_LIMIT)?;
    let hash = std::str::from_utf8(&checksum)
        .ok()
        .and_then(parse_checksum_line)
        .ok_or(DownloadError::BadChecksumFile)?;
    let text = String::from_utf8_lossy(&http.fetch(&offer.signature.url, "text/plain", SMALL_FILE_LIMIT)?).into_owned();
    let signature = parse(&text)?;
    let expected = statement(&offer.release.version, &offer.binary.name, &hash);
    let key = accept_statement(&signature, keys, &expected).inspect_err(|error| {
        tracing::error!(target: LOG, version = %offer.release.version, %error, "release signature refused");
    })?;
    Ok(Checked {
        hash,
        signature,
        key,
        text,
    })
}

#[cfg(test)]
mod tests;
