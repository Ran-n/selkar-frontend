/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 01:19:37.813196
+ Revised: 	2026/12/27 01:19:37.813196
*/

//! The one way to change the language: the flag of the one in use, which opens a list where each language is its flag and
//! its own name.

use dioxus::prelude::*;
use selkar_i18n::Lang;

use crate::entrance::drawing;
use crate::{use_device, use_strings};

/// The flag of `lang`, always the same size. The name stands beside it or in the button's label, so it is only seen.
#[component]
fn Flag(lang: Lang) -> Element {
    let file = match lang {
        Lang::English => include_str!("../assets/flags/gb.svg"),
        Lang::Galician => include_str!("../assets/flags/gl.svg"),
    };
    rsx! { span { class: "flag", "aria-hidden": "true", dangerous_inner_html: drawing(file) } }
}

/// The button and its list. `named` writes the language beside the flag; without it the flag stands alone.
#[component]
pub fn Languages(#[props(default)] named: bool) -> Element {
    let device = use_device();
    let current = device.lang();
    let label = format!("{}: {}", use_strings().settings.language, current.name());
    let mut is_open = use_signal(|| false);
    rsx! {
        div {
            class: "languages",
            onkeydown: move |event| {
                if event.key() == Key::Escape {
                    is_open.set(false);
                }
            },
            button {
                r#type: "button",
                class: if named { "named" } else { "alone" },
                title: "{label}",
                aria_label: "{label}",
                aria_expanded: is_open(),
                onclick: move |_| is_open.toggle(),
                Flag { lang: current }
                if named {
                    span { {current.name()} }
                }
            }
            if is_open() {
                // a press anywhere else closes the list, and so does Android's Back (packaging/android/MainActivity.kt)
                div { class: "veil", "data-back": "", onclick: move |_| is_open.set(false) }
                ul {
                    for lang in Lang::ALL {
                        li { key: "{lang.code()}",
                            button {
                                r#type: "button",
                                lang: lang.code(),
                                aria_current: if lang == current { "true" },
                                onclick: move |_| {
                                    device.choose(|choices| choices.lang = Some(lang));
                                    is_open.set(false);
                                },
                                Flag { lang }
                                span { {lang.name()} }
                            }
                        }
                    }
                }
            }
        }
    }
}
