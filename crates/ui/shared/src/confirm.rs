/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:37.676434
+ Revised: 	2026/12/24 15:15:37.676434
*/

//! Asking before something that can't be undone, in the place of the button that does it.

use dioxus::prelude::*;

use crate::{Button, Field, FieldKind, Weight, use_strings};

/// A question with yes and no, and a field for a note when it has a label.
#[component]
pub fn Confirm(
    question: &'static str,
    note: Option<(&'static str, Signal<String>)>,
    #[props(default)] disabled: bool,
    onanswer: EventHandler<bool>,
) -> Element {
    let texts = use_strings();
    rsx! {
        div { class: "confirm", role: "group", aria_label: question,
            p { class: "strong", {question} }
            if let Some((label, value)) = note {
                Field { label, kind: FieldKind::Text, value }
            }
            div { class: "actions",
                Button { label: texts.preorders.yes, weight: Weight::Primary, disabled, onclick: move |()| onanswer.call(true) }
                Button { label: texts.preorders.no, weight: Weight::Plain, disabled, onclick: move |()| onanswer.call(false) }
            }
        }
    }
}
