/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:28.221543
+ Revised: 	2026/12/24 17:23:36.676540
*/

//! `selkar-sign`: release keys and signatures. Shares the updater's own signature and naming
//! code, so what it writes is exactly what the app checks.
//!
//! The secret key is one line of hex. It is never printed, and `-` reads it from a hidden
//! prompt or a pipe so it never has to rest in a plain file.

use std::fs::OpenOptions;
use std::io::{IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

use selkar_updater::signature::hashes::digest_file;
use selkar_updater::signature::minisign::{accept_file, accept_statement, parse, sign, statement};
use selkar_updater::signature::{PublicKey, SecretKey, built_in_keys};
use selkar_updater::{APP, ReleaseFile, signature_name};
use semver::Version;

/// `keygen <secret-file>`: a new key, never over an existing file. Returns the public key.
///
/// # Errors
/// When the secret file already exists, cannot be created, or cannot be written.
pub fn keygen(secret_file: &Path) -> Result<String, String> {
    let key = SecretKey::generate().map_err(|error| error.to_string())?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(secret_file).map_err(|error| match error.kind() {
        std::io::ErrorKind::AlreadyExists => {
            format!("{} already exists; it is never overwritten", secret_file.display())
        }
        _ => format!("couldn't create {}: {error}", secret_file.display()),
    })?;
    if let Err(error) = writeln!(file, "{}", key.to_hex()).and_then(|()| file.sync_all()) {
        // A half-written secret is no key: take it away rather than leave it to be found later.
        drop(file);
        let removed = std::fs::remove_file(secret_file).map_err(|remove| format!("; it couldn't be removed: {remove}"));
        return Err(format!(
            "couldn't write {}: {error}{}",
            secret_file.display(),
            removed.err().unwrap_or_default()
        ));
    }
    Ok(describe(&key.public()))
}

/// `public <secret-file>`: the public key in hex (as the built-in list holds it) and minisign's form.
#[must_use]
pub fn public(secret: &SecretKey) -> String {
    describe(&secret.public())
}

fn describe(key: &PublicKey) -> String {
    format!("{}\n{}\n", key.to_hex(), key.to_minisign())
}

/// Reads the secret key from a file, or with `-` from a hidden prompt (terminal) or standard input.
///
/// # Errors
/// When the file, prompt or standard input cannot be read, or the text is not a secret key.
pub fn read_secret(source: &str) -> Result<SecretKey, String> {
    // Wiped when dropped: the key's text shouldn't stay in freed memory.
    let text: Zeroizing<String> = Zeroizing::new(if source == "-" {
        if std::io::stdin().is_terminal() {
            rpassword::prompt_password("Release secret key: ").map_err(|error| error.to_string())?
        } else {
            let mut text = String::new();
            std::io::stdin()
                .read_to_string(&mut text)
                .map_err(|error| error.to_string())?;
            text
        }
    } else {
        std::fs::read_to_string(source).map_err(|error| format!("couldn't read {source}: {error}"))?
    });
    SecretKey::from_hex(&text).map_err(|error| format!("that isn't a release secret key: {error}"))
}

fn file_name(asset: &Path) -> Result<String, String> {
    asset
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .ok_or_else(|| format!("{} isn't a file", asset.display()))
}

/// A release file's name, and the version it is signed as.
type Release = (String, Version);

/// The version in the name of one of selkar-backend's release files, `None` for any other name. The service has its own
/// repository and versions, and is released under the same key.
fn server_version(name: &str) -> Option<Version> {
    let rest = name.strip_prefix("selkar-backend-")?;
    let version = ["-linux-x86_64-portable", "-linux-aarch64-portable"]
        .iter()
        .find_map(|ending| rest.strip_suffix(ending))?;
    Version::parse(version).ok()
}

/// The file's name and the version it is signed as. Refuses files that aren't this version's release files, so signing
/// happens from the tag's checkout; the service's files say their own version.
fn checked_name(asset: &Path, version: &Version) -> Result<Release, String> {
    let name = file_name(asset)?;
    if ReleaseFile::ALL.iter().any(|file| file.name(version) == name) {
        Ok((name, version.clone()))
    } else if let Some(server) = server_version(&name) {
        Ok((name, server))
    } else {
        Err(format!(
            "{name} isn't one of {APP} {version}'s release files; sign from the release tag's checkout"
        ))
    }
}

/// `sign <secret-file> <asset>...`: writes `<asset>.minisig` next to each, as `version`. All or
/// nothing: every file is checked, read and signed before the first signature is written, and a
/// failed write takes back the ones this run wrote, so a retry never meets half a set.
///
/// # Errors
/// When a file is not this version's release file, is named twice, or already has a signature; when
/// a file cannot be read or signed; or when a signature cannot be written.
pub fn sign_assets(secret: &SecretKey, assets: &[&Path], version: &Version) -> Result<Vec<String>, String> {
    let (names, targets) = plan_signatures(assets, version)?;
    let mut texts = Vec::with_capacity(assets.len());
    for (asset, (name, version)) in assets.iter().zip(&names) {
        let digests = digest_file(asset).map_err(|error| format!("couldn't read {name}: {error}"))?;
        texts.push(
            sign(
                secret,
                &digests.blake2b,
                &statement(version, name, &digests.blake3_hex()),
            )
            .map_err(|error| error.to_string())?,
        );
    }
    write_all(&targets, &texts)
}

/// The release names of `assets` and the signature path beside each, after checking that every file
/// is this version's, none is named twice, and no signature exists yet.
fn plan_signatures(assets: &[&Path], version: &Version) -> Result<(Vec<Release>, Vec<PathBuf>), String> {
    let names = assets
        .iter()
        .map(|asset| checked_name(asset, version))
        .collect::<Result<Vec<_>, _>>()?;
    let targets: Vec<PathBuf> = assets
        .iter()
        .zip(&names)
        .map(|(asset, (name, _))| asset.with_file_name(signature_name(name)))
        .collect();
    if let Some(twice) = names
        .iter()
        .enumerate()
        .find_map(|(at, name)| names[..at].contains(name).then_some(&name.0))
    {
        return Err(format!("{twice} is named twice"));
    }
    // Never over an earlier signature, as keygen never writes over a key: remove it first.
    if let Some(existing) = targets.iter().find(|target| target.exists()) {
        return Err(format!(
            "{} already exists; remove it to sign again",
            existing.display()
        ));
    }
    Ok((names, targets))
}

/// Writes each signature in turn; when one write fails, the ones this run wrote are removed again.
fn write_all(targets: &[PathBuf], texts: &[String]) -> Result<Vec<String>, String> {
    let mut written: Vec<String> = Vec::new();
    for (target, text) in targets.iter().zip(texts) {
        if let Err(error) = write_signature(target, text) {
            let undone = targets
                .iter()
                .take(written.len())
                .filter_map(|done| std::fs::remove_file(done).err());
            let left: Vec<String> = undone.map(|error| error.to_string()).collect();
            let note = if left.is_empty() {
                String::new()
            } else {
                format!("; not all removed: {}", left.join(", "))
            };
            return Err(format!("{error}; the signatures this run wrote were removed{note}"));
        }
        written.push(target.display().to_string());
    }
    Ok(written)
}

/// Writes one new signature file; a half-written one is removed, so it can't block the next try.
fn write_signature(target: &Path, text: &str) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(target)
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::AlreadyExists => {
                format!("{} already exists; remove it to sign again", target.display())
            }
            _ => format!("couldn't create {}: {error}", target.display()),
        })?;
    if let Err(error) = file.write_all(text.as_bytes()) {
        drop(file);
        let removed = std::fs::remove_file(target)
            .err()
            .map(|e| format!("; it couldn't be removed: {e}"));
        return Err(format!(
            "couldn't write {}: {error}{}",
            target.display(),
            removed.unwrap_or_default()
        ));
    }
    Ok(())
}

/// `verify <asset>...`: each `.minisig` holds for its file, as `version`, by one of `keys`.
///
/// # Errors
/// When a file is not this version's release file, its signature is missing or unreadable, or the
/// signature does not hold for the file under one of `keys`.
pub fn verify_assets(assets: &[&Path], version: &Version, keys: &[PublicKey]) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    for asset in assets {
        let (name, version) = checked_name(asset, version)?;
        let signature_file = asset.with_file_name(signature_name(&name));
        let text = std::fs::read_to_string(&signature_file)
            .map_err(|error| format!("couldn't read {}: {error}", signature_file.display()))?;
        let digests = digest_file(asset).map_err(|error| format!("couldn't read {name}: {error}"))?;
        let signature = parse(&text).map_err(|error| format!("{name}: {error}"))?;
        let key = accept_statement(&signature, keys, &statement(&version, &name, &digests.blake3_hex()))
            .map_err(|error| format!("{name}: {error}"))?;
        accept_file(&signature, &key, &digests.blake2b).map_err(|error| format!("{name}: {error}"))?;
        lines.push(format!("{name}: signed by {}", key.to_minisign()));
    }
    Ok(lines)
}

/// `keys`: the built-in keys in minisign's form, signing key first.
#[must_use]
pub fn keys() -> String {
    built_in_keys().iter().map(|key| key.to_minisign() + "\n").collect()
}

/// `names`: every file `version`'s release carries, one a line, without the `.b3` and `.minisig` beside each.
#[must_use]
pub fn names(version: &Version) -> String {
    ReleaseFile::ALL.iter().map(|file| file.name(version) + "\n").collect()
}

/// The command summary, printed for `--help` and after a bad command line.
pub const USAGE: &str = "\
selkar-sign — release keys and signatures for selkar

  selkar-sign keygen <secret-file>          make a new key (never overwrites); prints its public key
  selkar-sign public <secret-file>          print the public key (hex, then minisign's form)
  selkar-sign sign <secret-file> <file>...  write <file>.minisig next to each release file
  selkar-sign verify <file>...              check each file against the keys built into the app
  selkar-sign names                         print the name of every file this version's release carries
  selkar-sign keys                          print the built-in keys, signing key first

<secret-file> may be `-`: a hidden prompt in a terminal, otherwise standard input.
selkar-backend's release files are signed and checked too, as the version in their names.";
