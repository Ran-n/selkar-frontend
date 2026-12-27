/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:34.814611
+ Revised: 	2026/12/27 01:24:16.049590
*/

//! The look, the controls and the state every screen uses. Colours are roles in `assets/theme.css`, each with a
//! dark value in `assets/dark.css`; which holds follows the device or the person's choice.

mod bars;
mod confirm;
mod controls;
mod device;
mod entrance;
mod languages;
mod loading;
mod memory;
mod outside;
mod preorder;
mod session;

pub use bars::use_bars;
pub use confirm::Confirm;
pub use controls::{Area, Back, Button, Choice, Field, FieldKind, Problem, Weight};
pub use device::{Device, colours_of, use_device, use_device_choices};
pub use entrance::Entrance;
pub use languages::Languages;
pub use loading::{Loaded, Trouble, use_loaded};
pub use memory::{Kept, Memory, use_keep, use_memory, use_remembered};
pub use outside::{open_page, show_file};
pub use preorder::{Asked, Facts, History, StatusChip, moment_text};
pub use session::{SignedIn, use_account, use_failure, use_signed_in};

use selkar_i18n::{Lang, Strings};

/// The style sheet, compiled in so the first frame is already styled on every platform.
pub const THEME: &str = include_str!("../assets/theme.css");

/// The texts in the language the shell provides.
#[must_use]
pub fn use_strings() -> &'static Strings {
    use_lang().strings()
}

/// The language of every text.
#[must_use]
pub fn use_lang() -> Lang {
    use_device().lang()
}
