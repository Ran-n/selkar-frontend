/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 00:19:31.673997
+ Revised: 	2026/12/25 00:19:31.673997
*/

//! Whether a setup that an update started is still at work, from the file that holds its process id. The administrator's
//! run asks before it starts another one, and the app before it says that one stopped.

use std::io::{self, Read};
use std::path::Path;
use std::time::SystemTime;

use selkar_desktop::process_running_since;

/// The most read of a note or a process id's file; both are a few short lines.
const NOTE_LIMIT: u64 = 2048;

/// The start of a text file, whatever its size.
pub fn read_note_text(path: &Path) -> io::Result<String> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)?.take(NOTE_LIMIT).read_to_end(&mut bytes)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Whether process `pid` is running and started before `note`, which holds its id, was written.
pub fn running_since(pid: u32, note: &Path) -> bool {
    let written = std::fs::metadata(note)
        .and_then(|meta| meta.modified())
        .unwrap_or_else(|error| {
            tracing::warn!(target: "selkar::update", %error, "the installer's note has no readable time");
            SystemTime::now()
        });
    process_running_since(pid, written)
}

/// Whether the administrator's setup whose process id is in `started` is running. It deletes the file as it finishes,
/// so none means none is.
pub fn admin_setup_running(started: &Path) -> bool {
    match read_note_text(started) {
        Ok(text) => text.trim().parse().is_ok_and(|pid| running_since(pid, started)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => false,
        Err(error) => {
            tracing::warn!(target: "selkar::update", %error, "the administrator's setup's process id couldn't be read");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_holds_anything_but_a_process_id_is_no_running_setup() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("id");
        assert!(!admin_setup_running(&file), "none");
        for text in ["", "a word", "-1", "99999999999999999999"] {
            std::fs::write(&file, text).expect("the file");
            assert!(!admin_setup_running(&file), "{text:?}");
        }
    }

    #[test]
    fn a_long_file_is_cut_not_read_whole() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("id");
        std::fs::write(&file, "7".repeat(100_000)).expect("the file");
        assert_eq!(read_note_text(&file).expect("its start").len(), 2048);
        assert!(!admin_setup_running(&file));
    }
}
