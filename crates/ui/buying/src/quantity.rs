/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:37.035515
+ Revised: 	2026/12/24 15:15:37.035515
*/

//! Choosing how many units, by writing or with a button at each side.

use dioxus::prelude::*;
use selkar_ui_shared::use_strings;

/// A number from `least` to `most`. What is written outside them counts, and the server's answer says so.
#[component]
pub fn Quantity(value: Signal<i32>, least: i32, most: i32) -> Element {
    let texts = &use_strings().preorders;
    // a new number makes a new field, because a field only shows the value it starts with
    let mut presses = use_signal(|| 0);
    let mut step = move |by: i32| {
        let next = (value() + by).clamp(least, most);
        value.set(next);
        presses += 1;
    };
    rsx! {
        div { class: "stepper", role: "group", aria_label: texts.how_many,
            span { class: "strong", {texts.how_many} }
            button {
                r#type: "button",
                class: "plain",
                aria_label: texts.fewer,
                disabled: value() <= least,
                onclick: move |_| step(-1),
                "−"
            }
            for press in [presses()] {
                input {
                    key: "{press}",
                    aria_label: texts.how_many,
                    inputmode: "numeric",
                    initial_value: "{value.peek()}",
                    oninput: move |event| value.set(event.value().trim().parse().unwrap_or(0)),
                }
            }
            button {
                r#type: "button",
                class: "plain",
                aria_label: texts.more,
                disabled: value() >= most,
                onclick: move |_| step(1),
                "+"
            }
        }
    }
}
