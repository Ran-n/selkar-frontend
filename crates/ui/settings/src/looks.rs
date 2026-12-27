/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 17:08:54.157670
+ Revised: 	2026/12/27 01:24:15.971535
*/

//! The language and the look of this device.

use dioxus::prelude::*;
use selkar_device::Theme;
use selkar_ui_shared::{Languages, use_device, use_strings};

/// Both choices.
#[component]
pub fn Looks() -> Element {
    let words = &use_strings().settings;
    let device = use_device();
    let chosen = device.choices();
    let themes = Theme::ALL.map(|theme| match theme {
        Theme::System => (theme, words.as_system),
        Theme::Light => (theme, words.light),
        Theme::Dark => (theme, words.dark),
    });
    rsx! {
        section { class: "card",
            h2 { {words.settings} }
            div { class: "setting",
                span { "aria-hidden": "true", {words.language} }
                Languages { named: true }
            }
            fieldset { class: "options",
                legend { {words.look} }
                for (theme, name) in themes {
                    button {
                        key: "{name}",
                        r#type: "button",
                        aria_pressed: chosen.theme == theme,
                        onclick: move |_| device.choose(|choices| choices.theme = theme),
                        {name}
                    }
                }
            }
        }
    }
}
