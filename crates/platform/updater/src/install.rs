/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:25.614743
+ Revised: 	2026/12/25 00:19:32.877284
*/

//! Putting a verified download in place of the running program, restarting it, and clearing
//! what earlier downloads left behind. Replacing and launching are ports, so tests never
//! replace the test binary itself.

use std::fs::DirEntry;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};

use semver::Version;
use thiserror::Error;

use crate::debug;
use crate::download::VerifiedFile;

pub(crate) mod at_work;
mod elevation;
mod helper;
mod reason;
mod replacing;
mod setup;

pub use elevation::{REPLACE_FLAG, Route, elevation_declined, route, run_elevated_replace};
pub use helper::{HelperExit, HelperPorts, Scene, SetupLauncher, Trust, run_helper};
pub use reason::HelperReason;
pub use replacing::{Replacement, copy_has_hash, replace_program_file};
pub use setup::{
    ADMIN_LOG, ADMIN_PID, PENDING_NOTE, PendingSetup, Reopen, RunningCopy, SetupRun, setup_log_name, staged_setup_name,
};

/// A verified download, as the replacement needs it: where it is, its BLAKE3 hash, and the
/// `.minisig` text the administrator's run checks.
pub trait Staged {
    /// The path of the verified file.
    fn path(&self) -> &Path;
    /// The BLAKE3 hash the signed statement gives, as hex.
    fn blake3(&self) -> &str;
    /// The `.minisig` text it was checked against.
    fn signature(&self) -> &str;
    /// The version it is and its release page, when it came from a release.
    fn release(&self) -> Option<(&Version, &str)> {
        None
    }
}

impl Staged for VerifiedFile {
    fn path(&self) -> &Path {
        VerifiedFile::path(self)
    }

    fn blake3(&self) -> &str {
        VerifiedFile::blake3(self)
    }

    fn signature(&self) -> &str {
        VerifiedFile::signature(self)
    }

    fn release(&self) -> Option<(&Version, &str)> {
        Some((&self.version, &self.page))
    }
}

/// Every temporary download file starts with this.
pub const DOWNLOAD_PREFIX: &str = "selkar-update-";
/// Older leftovers are deleted at start: the 30-minute download limit plus 10.
pub const LEFTOVER_AGE: Duration = Duration::from_mins(40);

/// Puts a verified download in place of the running program.
pub trait Replacer: Send + Sync {
    /// Whether an update could be put in place, asked before anything is downloaded.
    ///
    /// # Errors
    /// [`InstallError::Replace`] when the system wants something from the person first.
    fn ready(&self) -> Result<(), InstallError> {
        Ok(())
    }

    /// Waits for what came of an update the system was handed. The other ways are done once they return.
    ///
    /// # Errors
    /// [`InstallError::Cancelled`] when the person declined, or [`InstallError::Replace`] when the system refused it.
    fn outcome(&self) -> Result<(), InstallError> {
        Ok(())
    }

    /// Puts the verified file in place of the program.
    ///
    /// # Errors
    /// [`InstallError::Replace`] when the program cannot be replaced.
    fn replace(&self, file: &dyn Staged) -> Result<(), InstallError>;

    /// Starts the new version once this copy has closed: the replaced program itself, unless the
    /// replacement installs through a setup, which starts it when it ends.
    ///
    /// # Errors
    /// When the program or the setup cannot be started.
    fn restart(&self, program: &Path, arguments: &[String]) -> io::Result<()> {
        selkar_desktop::launch_detached(program, arguments)
    }

    /// Whether [`Replacer::restart`] runs a setup, which installs the update, rather than an
    /// already replaced program: a failure to start it means nothing was updated.
    fn installs_on_restart(&self) -> bool {
        false
    }
}

/// Why an update could not be installed.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum InstallError {
    /// The user cancelled before the program was replaced.
    #[error("the update was cancelled")]
    Cancelled,
    /// The program could not be replaced; the message says why.
    #[error("{0}")]
    Replace(String),
    /// The folder needs an administrator and the person said no to the prompt.
    #[error("administrator permission wasn't given")]
    NoPermission,
    /// The administrator's run refused or failed; its note says why.
    #[error("the administrator step couldn't replace the program: {detail}")]
    Administrator {
        /// Why, when the note carried a known code.
        reason: Option<HelperReason>,
        /// The note's text, for the log.
        detail: String,
    },
    /// The installer started on the way out stopped before it finished; its log says why.
    #[error("the installer stopped before it finished; its log: {log}")]
    Setup {
        /// The installer's log file.
        log: PathBuf,
    },
}

/// Steps 5–6: one last cancel check, then the swap. The download is deleted either way.
///
/// # Errors
/// [`InstallError::Cancelled`] when Cancel was pressed first, or [`InstallError::Replace`] when the
/// program cannot be replaced.
pub fn install(file: VerifiedFile, replacer: &dyn Replacer, cancel: &AtomicBool) -> Result<(), InstallError> {
    if cancel.load(Ordering::SeqCst) {
        return Err(InstallError::Cancelled);
    }
    let result = replacer.replace(&file);
    match &result {
        Ok(()) => tracing::info!(target: "selkar::update", "update installed"),
        Err(error) => tracing::error!(target: "selkar::update", %error, "could not replace the program"),
    }
    drop(file);
    result
}

/// `<cache>/updates`, or in a debug build the `SELKAR_UPDATE_DIR` override.
pub fn download_folder(cache: &Path) -> PathBuf {
    debug::value(debug::DIR_VAR).map_or_else(|| cache.join("updates"), PathBuf::from)
}

/// Deletes downloads older than [`LEFTOVER_AGE`]; younger ones may be another window's live
/// download, and other files are never touched. Returns how many were deleted.
pub fn clean_leftovers(folder: &Path, now: SystemTime) -> usize {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        // A missing folder is the normal first run; any other failure is logged.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return 0,
        Err(error) => {
            tracing::warn!(target: "selkar::update", %error, "could not read the download folder; old downloads stay");
            return 0;
        }
    };
    entries
        .map(|entry| clean_entry(entry, now))
        .filter(|deleted| *deleted)
        .count()
}

/// Deletes one entry of the download folder if it is an old download; true when it was deleted.
/// Logs by file name only: the folder path holds the user's name.
fn clean_entry(entry: io::Result<DirEntry>, now: SystemTime) -> bool {
    let entry = match entry {
        Ok(entry) => entry,
        Err(error) => {
            tracing::warn!(target: "selkar::update", %error, "could not read an entry of the download folder");
            return false;
        }
    };
    let name = entry.file_name().to_string_lossy().into_owned();
    match is_old_download(&entry, now) {
        Ok(false) => false,
        Ok(true) => match std::fs::remove_file(entry.path()) {
            Ok(()) => true,
            Err(error) => {
                tracing::warn!(target: "selkar::update", file = %name, %error, "could not delete an old download");
                false
            }
        },
        Err(error) => {
            tracing::warn!(target: "selkar::update", file = %name, %error, "could not read an old download's age; it stays");
            false
        }
    }
}

/// Whether the entry is a plain file named as a download and dated more than [`LEFTOVER_AGE`] from now.
/// A file whose age can't be read is an error, not "not old": it is logged, not silently kept.
fn is_old_download(entry: &DirEntry, now: SystemTime) -> io::Result<bool> {
    let name = entry.file_name().to_string_lossy().into_owned();
    if !name.starts_with(DOWNLOAD_PREFIX) {
        return Ok(false);
    }
    let meta = entry.metadata()?;
    if !meta.is_file() {
        return Ok(false);
    }
    let modified = meta.modified()?;
    // Dated far ahead means the clock was set back since: as stale as one far behind. A few
    // minutes ahead (a clock nudged back) may still be another copy's live download.
    let apart = now.duration_since(modified).unwrap_or_else(|ahead| ahead.duration());
    Ok(apart > LEFTOVER_AGE)
}

#[cfg(test)]
mod tests {
    use std::fs::{File, FileTimes};

    use super::*;

    fn touch(folder: &Path, name: &str, age: Duration) -> PathBuf {
        let path = folder.join(name);
        let file = File::create(&path).unwrap();
        file.set_times(FileTimes::new().set_modified(SystemTime::now() - age))
            .unwrap();
        path
    }

    #[test]
    fn deletes_only_old_downloads() {
        let folder = tempfile::tempdir().unwrap();
        let old = touch(folder.path(), "selkar-update-old", Duration::from_mins(41));
        let young = touch(folder.path(), "selkar-update-young", Duration::from_mins(5));
        let other = touch(folder.path(), "notes.txt", Duration::from_mins(99));
        std::fs::create_dir(folder.path().join("selkar-update-folder")).unwrap();
        assert_eq!(clean_leftovers(folder.path(), SystemTime::now()), 1);
        assert!(!old.exists());
        assert!(young.exists() && other.exists() && folder.path().join("selkar-update-folder").exists());
    }

    #[test]
    fn a_download_dated_far_ahead_is_stale_but_one_a_little_ahead_may_be_live() {
        let folder = tempfile::tempdir().unwrap();
        let file = touch(folder.path(), "selkar-update-ahead", Duration::ZERO);
        // Seen from five minutes before its date (a clock nudged back): kept.
        assert_eq!(
            clean_leftovers(folder.path(), SystemTime::now() - Duration::from_mins(5)),
            0
        );
        assert!(file.exists());
        // Seen from two hours before (the clock set back): deleted.
        assert_eq!(
            clean_leftovers(folder.path(), SystemTime::now() - Duration::from_hours(2)),
            1
        );
        assert!(!file.exists());
    }

    #[test]
    fn a_missing_folder_is_nothing_to_clean() {
        assert_eq!(clean_leftovers(Path::new("does/not/exist"), SystemTime::now()), 0);
    }
}
