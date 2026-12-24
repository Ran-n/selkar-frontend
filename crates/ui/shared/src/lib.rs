/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:34.814611
+ Revised: 	2026/12/24 16:05:14.506151
*/

//! The look, the controls and the state every screen uses. Colours are roles in `assets/theme.css`, each with a light and
//! a dark value that follows the device.

mod confirm;
mod controls;
mod loading;
mod memory;
mod preorder;
mod session;

pub use confirm::Confirm;
pub use controls::{Area, Button, Choice, Field, FieldKind, Problem, Weight};
pub use loading::{Loaded, Trouble, use_loaded};
pub use memory::{Kept, Memory, use_keep, use_memory, use_remembered};
pub use preorder::{Asked, Facts, History, StatusChip, moment_text};
pub use session::{SignedIn, use_account, use_failure, use_signed_in};

use dioxus::prelude::*;
use selkar_i18n::{Lang, Strings};

/// The style sheet, compiled in so the first frame is already styled on every platform.
pub const THEME: &str = include_str!("../assets/theme.css");

/// The texts in the language the shell provides.
#[must_use]
pub fn use_strings() -> &'static Strings {
    use_lang().strings()
}

/// The language the shell provides.
#[must_use]
pub fn use_lang() -> Lang {
    *use_context::<Signal<Lang>>().read()
}
