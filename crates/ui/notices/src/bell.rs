/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:46:33.329174
+ Revised: 	2026/12/24 16:05:17.329384
*/

//! The way to the list.

use dioxus::prelude::*;
use selkar_i18n::fill;
use selkar_ui_shared::use_strings;

/// The most the bell counts to.
const MOST: i64 = 99;

/// A bell with the number of unread entries.
#[component]
pub fn Bell(unread: i64, is_current: bool, onopen: EventHandler<()>) -> Element {
    let texts = &use_strings().notices;
    let name = if unread > 0 {
        fill(texts.unread, &[&unread.to_string()])
    } else {
        texts.notices.to_owned()
    };
    let count = if unread > MOST {
        format!("{MOST}+")
    } else {
        unread.to_string()
    };
    rsx! {
        button {
            r#type: "button",
            class: "bell",
            aria_label: name,
            aria_current: if is_current { "page" },
            onclick: move |_| onopen.call(()),
            svg { view_box: "0 0 24 24", width: "24", height: "24", "aria-hidden": "true",
                path { d: "M12 3a6 6 0 0 0-6 6v4l-2 4h16l-2-4V9a6 6 0 0 0-6-6z" }
                path { d: "M10 20a2 2 0 0 0 4 0" }
            }
            if unread > 0 {
                span { class: "count", {count} }
            }
        }
    }
}
