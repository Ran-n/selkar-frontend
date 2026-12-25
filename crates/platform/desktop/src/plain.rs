/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 00:19:31.642313
+ Revised: 	2026/12/25 00:19:31.642313
*/

//! Reading a file somebody else may change or replace at any moment, for an administrator's run. The file is opened
//! once, without following a link in its place, and what is checked and read is that open file, so nothing swapped in
//! between can take its place.

use std::fs::{File, Metadata, OpenOptions};
use std::io::{self, Read};
use std::path::Path;

/// The bytes of the plain file at `path`, at most `limit` of them.
///
/// # Errors
/// When it is longer, is a link or anything else that isn't a file, or can't be read.
pub fn read_plain(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    let file = open_itself(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() || is_link(&meta) {
        return Err(refuse("a link, or something other than a file, can't be used"));
    }
    // Never past the limit, whatever the size said: the file can grow while it is read.
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(refuse("the file is too large"));
    }
    Ok(bytes)
}

fn refuse(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, why)
}

/// Opens what stands at `path` itself: a link is opened as a link. A named pipe can't act as whoever opens it.
#[cfg(windows)]
fn open_itself(path: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, SECURITY_IDENTIFICATION,
    };
    OpenOptions::new()
        .read(true)
        // BACKUP_SEMANTICS lets a folder be opened too, so it is refused for what it is
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
        .security_qos_flags(SECURITY_IDENTIFICATION)
        .open(path)
}

/// Only Windows has an administrator's run; elsewhere a link is refused by its name.
#[cfg(not(windows))]
fn open_itself(path: &Path) -> io::Result<File> {
    if std::fs::symlink_metadata(path)?.file_type().is_symlink() {
        return Err(refuse("a link, or something other than a file, can't be used"));
    }
    OpenOptions::new().read(true).open(path)
}

#[cfg(windows)]
fn is_link(meta: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
    meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn is_link(meta: &Metadata) -> bool {
    meta.file_type().is_symlink()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_file_is_read_up_to_its_limit() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("file");
        std::fs::write(&path, b"12345").unwrap();
        assert_eq!(read_plain(&path, 5).unwrap(), b"12345");
        assert!(read_plain(&path, 4).unwrap_err().to_string().contains("too large"));
        let missing = read_plain(&folder.path().join("none"), 5).unwrap_err();
        assert_eq!(missing.kind(), io::ErrorKind::NotFound);
    }

    #[cfg(windows)]
    #[test]
    fn a_folder_is_refused() {
        let folder = tempfile::tempdir().unwrap();
        let error = read_plain(folder.path(), 5).unwrap_err();
        assert!(error.to_string().contains("something other than a file"), "{error}");
    }

    /// A junction, which any user can make, stands where the file was.
    #[cfg(windows)]
    #[test]
    fn a_junction_is_refused() {
        let folder = tempfile::tempdir().unwrap();
        let link = folder.path().join("link");
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .args([&link, folder.path()])
            .output()
            .unwrap();
        assert!(made.status.success(), "the junction couldn't be made");
        let error = read_plain(&link, 5).unwrap_err();
        assert!(error.to_string().contains("a link"), "{error}");
    }
}
