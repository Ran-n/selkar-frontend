/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:13.118320
+ Revised: 	2026/12/24 12:22:13.118320
*/

//! The look and the controls every screen uses. Colours are roles in `assets/theme.css`, each with a
//! light and a dark value that follows the device.

use dioxus::prelude::*;
use selkar_i18n::{Lang, Strings};

/// The style sheet, compiled in so the first frame is already styled on every platform.
pub const THEME: &str = include_str!("../assets/theme.css");

/// The texts in the language the shell provides.
#[must_use]
pub fn use_strings() -> &'static Strings {
    use_context::<Signal<Lang>>().read().strings()
}

/// The screen's one main button.
#[component]
pub fn PrimaryButton(label: &'static str, disabled: bool, onclick: EventHandler<()>) -> Element {
    rsx! {
        button { class: "primary", r#type: "button", disabled, onclick: move |_| onclick.call(()), {label} }
    }
}
