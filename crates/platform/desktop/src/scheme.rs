/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:09.463883
+ Revised: 	2026/12/24 17:23:30.599441
*/

//! Whether the system asks for dark apps.

/// Whether Windows gives apps its dark mode, which the web view's `prefers-color-scheme` follows. Light when it can't be
/// read, and on other systems, as the web view starts.
#[must_use]
pub fn system_is_dark() -> bool {
    #[cfg(windows)]
    return winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .and_then(|key| key.get_value::<u32, _>("AppsUseLightTheme"))
        .is_ok_and(|light| light == 0);
    #[cfg(not(windows))]
    false
}
