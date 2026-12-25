/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 17:08:54.085117
+ Revised: 	2026/12/26 00:12:22.710127
*/

//! The settings: what is chosen for this device, the updates, and who made the app. Signed in they are on the account's
//! screen; before that they are behind the first screen's corner.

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
