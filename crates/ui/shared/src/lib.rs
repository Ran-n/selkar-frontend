//! The look, the controls and the state every screen uses. Colours are roles in `assets/theme.css`, each with a light and
//! a dark value that follows the device.

mod controls;
mod session;

pub use controls::{Area, Button, Field, FieldKind, Problem, Weight};
pub use session::{SignedIn, use_account, use_failure, use_signed_in};

use dioxus::prelude::*;
use selkar_i18n::{Lang, Strings};

/// The style sheet, compiled in so the first frame is already styled on every platform.
pub const THEME: &str = include_str!("../assets/theme.css");

/// The texts in the language the shell provides.
#[must_use]
pub fn use_strings() -> &'static Strings {
    use_context::<Signal<Lang>>().read().strings()
}
