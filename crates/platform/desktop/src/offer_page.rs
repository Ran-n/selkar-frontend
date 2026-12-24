/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 11:55:16.882927
+ Revised: 	2026/12/24 17:23:29.973580
*/

//! A message of the system's own, for when the app can't open its window.

/// Shows `text` and waits; OK opens `page` in the browser. On other systems it is only logged.
pub fn offer_page(title: &str, text: &str, page: &str) {
    #[cfg(windows)]
    windows::offer_page(title, text, page);
    #[cfg(not(windows))]
    tracing::error!(title, page, "{text}");
}

#[cfg(windows)]
mod windows {
    use std::ffi::OsStr;
    use std::ptr::null_mut;

    use windows_sys::Win32::UI::WindowsAndMessaging::{IDOK, MB_ICONWARNING, MB_OKCANCEL, MessageBoxW};

    use crate::shell::{open, wide};

    pub(super) fn offer_page(title: &str, text: &str, page: &str) {
        let [title, text] = [title, text].map(|text| wide(OsStr::new(text)));
        #[expect(
            unsafe_code,
            reason = "both strings end in a zero and outlive the call; no owner window is given"
        )]
        let pressed = unsafe { MessageBoxW(null_mut(), text.as_ptr(), title.as_ptr(), MB_OKCANCEL | MB_ICONWARNING) };
        if pressed == IDOK {
            open(OsStr::new(page));
        }
    }
}
