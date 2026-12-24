/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:48.999176
+ Revised: 	2026/12/24 17:23:38.609167
*/

//! The web app's side: nothing, since the site always serves the newest version.

use dioxus::prelude::*;

/// Starts nothing.
pub fn use_updates() {}

/// Never has news.
#[component]
pub fn News() -> Element {
    rsx! {}
}

/// Has no part in the settings.
#[component]
pub fn UpdatesCard() -> Element {
    rsx! {}
}
