/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 17:08:54.157670
+ Revised: 	2026/12/24 17:23:37.497291
*/

//! The language and the look of this device.

use dioxus::prelude::*;
use selkar_device::Theme;
use selkar_i18n::Lang;
use selkar_ui_shared::{use_device, use_strings};

/// Both choices.
#[component]
pub fn Looks() -> Element {
    let words = &use_strings().settings;
    let device = use_device();
    let chosen = device.choices();
    let languages = std::iter::once((None, words.as_system)).chain(Lang::ALL.map(|lang| (Some(lang), lang.name())));
    let themes = Theme::ALL.map(|theme| match theme {
        Theme::System => (theme, words.as_system),
        Theme::Light => (theme, words.light),
        Theme::Dark => (theme, words.dark),
    });
    rsx! {
        section { class: "card",
            h2 { {words.settings} }
            fieldset { class: "options",
                legend { {words.language} }
                for (lang, name) in languages {
                    button {
                        key: "{name}",
                        r#type: "button",
                        lang: lang.map(Lang::code),
                        aria_pressed: chosen.lang == lang,
                        onclick: move |_| device.choose(|choices| choices.lang = lang),
                        {name}
                    }
                }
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
