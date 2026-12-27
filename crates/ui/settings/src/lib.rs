/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 17:08:54.085117
+ Revised: 	2026/12/27 01:24:15.945791
*/

//! The settings: what is chosen for this device, the updates, and who made the app. They are on the
//! account's screen; before the sign-in only the language can be changed (`crates/ui/shared/src/languages.rs`).

mod about;
mod looks;

use dioxus::prelude::*;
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
