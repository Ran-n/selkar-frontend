/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:46:32.826712
+ Revised: 	2026/12/24 16:57:32.682492
*/

//! The computer's own notifications, for what comes while the app runs.

use notify_rust::Notification;

use crate::Tapped;

const LOG: &str = "selkar::notices";
/// The app's name to the system; Windows shows nothing from a name it doesn't know.
#[cfg(windows)]
const APP: &str = "com.breren.selkar";

/// Whether [`show`] does something here.
pub const SHOWS: bool = true;
/// Whether a token will come.
pub const PUSHES: bool = false;

/// Makes the app known to the system.
pub fn start(_words: &str, _account: i64) {
    #[cfg(windows)]
    if let Err(error) = known() {
        tracing::warn!(target: LOG, %error, "Windows doesn't know the app; it may show no notifications");
    }
}

#[cfg(windows)]
fn known() -> windows_registry::Result<()> {
    let key = windows_registry::CURRENT_USER.create(format!(r"Software\Classes\AppUserModelId\{APP}"))?;
    key.set_string("DisplayName", "Selkar")
}

/// Nothing to take away.
pub fn stop() {}

/// Nothing to ask: computers let apps notify.
pub fn ask() {}

/// Shows a notification, from a thread of its own because the system may take a while.
pub fn show(text: &str) {
    let mut notification = Notification::new();
    notification.appname("Selkar").summary("Selkar").body(text);
    #[cfg(windows)]
    notification.app_id(APP);
    std::thread::spawn(move || {
        if let Err(error) = notification.show() {
            tracing::warn!(target: LOG, %error, "the system showed no notification");
        }
    });
}

/// No pushes, so no token.
#[must_use]
pub fn token() -> Option<String> {
    None
}

/// No pushes, so none is pressed.
#[must_use]
pub fn tapped() -> Option<Tapped> {
    None
}
