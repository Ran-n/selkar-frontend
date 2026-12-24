/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:13.863813
+ Revised: 	2026/12/24 12:22:13.863813
*/

//! The shell: provides the language and the server to every screen, and places them.

use dioxus::prelude::*;
use selkar_backend_client::Backend;
use selkar_locale::device_language;
use selkar_ui_home::Home;
use selkar_ui_shared::THEME;

/// The whole app.
#[component]
pub fn Shell() -> Element {
    let lang = use_context_provider(|| Signal::new(device_language()));
    use_context_provider(Backend::for_this_build);
    rsx! {
        document::Title { "Selkar" }
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1, viewport-fit=cover" }
        style { {THEME} }
        div { lang: lang.read().code(), Home {} }
    }
}
