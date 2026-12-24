/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 17:08:49.681215
+ Revised: 	2026/12/24 17:23:30.698426
*/

//! Windows' own way to open a file or a page.

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr::null_mut;

use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// `text` as Windows takes it, with its closing zero.
pub(crate) fn wide(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain([0]).collect()
}

/// Opens `what`, a path or an address, in the program for its kind.
pub(crate) fn open(what: &OsStr) {
    let (what, verb) = (wide(what), wide(OsStr::new("open")));
    #[expect(
        unsafe_code,
        reason = "both strings end in a zero and outlive the call; the rest may be null"
    )]
    let opened = unsafe {
        ShellExecuteW(
            null_mut(),
            verb.as_ptr(),
            what.as_ptr(),
            null_mut(),
            null_mut(),
            SW_SHOWNORMAL,
        )
    };
    // the documented answer: above 32 when it worked
    if opened as usize <= 32 {
        tracing::error!(code = opened as usize, "it could not be opened");
    }
}
