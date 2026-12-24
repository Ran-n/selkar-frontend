/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 17:08:49.101878
+ Revised: 	2026/12/24 17:23:30.051439
*/

//! Opening a file in the program the person uses for it.

use std::path::Path;

/// Opens `path` in the system's program for its kind. A failure is logged: the caller also shows where the file is.
pub fn open(path: &Path) {
    #[cfg(windows)]
    crate::shell::open(path.as_os_str());
    #[cfg(not(windows))]
    {
        let opener = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
        let started = std::process::Command::new(opener).arg(path).spawn();
        // it answers at once, and is waited for so that nothing of it stays behind
        let ended = started.and_then(|mut opener| opener.wait());
        if !ended.is_ok_and(|status| status.success()) {
            tracing::error!(opener, "the file could not be opened");
        }
    }
}
