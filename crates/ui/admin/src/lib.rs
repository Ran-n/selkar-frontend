/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:08:17.694483
+ Revised: 	2026/12/25 16:08:17.694483
*/

//! What admins do: approve shops, and set account types.

mod kinds;
mod waiting;

use dioxus::prelude::*;
use selkar_ui_shared::use_strings;

/// The admin screen.
#[component]
pub fn AdminScreen() -> Element {
    let texts = use_strings();
    rsx! {
        main { class: "page",
            h1 { {texts.admin} }
            waiting::Waiting {}
            kinds::Kinds {}
        }
    }
}
