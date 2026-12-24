/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 17:08:54.085117
+ Revised: 	2026/12/24 17:23:37.405446
*/

//! The settings: what is chosen for this device, the updates, and who made the app. Signed in they are on the account's
//! screen; before that they fold away under the sign-in.

mod about;
mod looks;

use dioxus::prelude::*;
use selkar_ui_shared::use_strings;
use selkar_ui_updates::UpdatesCard;

use crate::about::About;
use crate::looks::Looks;

/// Every setting, one card each.
#[component]
pub fn Settings() -> Element {
    rsx! {
        Looks {}
        UpdatesCard {}
        About {}
    }
}

/// The same, folded away under its name.
#[component]
pub fn FoldedSettings() -> Element {
    let texts = use_strings();
    rsx! {
        details { class: "settings",
            summary { {texts.settings.settings} }
            div { class: "stack", Settings {} }
        }
    }
}
