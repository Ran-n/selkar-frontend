/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:46:33.110004
+ Revised: 	2026/12/24 16:57:32.749889
*/

//! The web has only the list.

use crate::Tapped;

/// Whether [`show`] does something here.
pub const SHOWS: bool = false;
/// Whether a token will come.
pub const PUSHES: bool = false;

/// Nothing to prepare.
pub fn start(_words: &str, _account: i64) {}

/// Nothing to take away.
pub fn stop() {}

/// Nothing to ask.
pub fn ask() {}

/// Shows nothing.
pub fn show(_text: &str) {}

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
