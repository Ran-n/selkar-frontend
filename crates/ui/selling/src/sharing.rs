/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:37.199783
+ Revised: 	2026/12/25 17:58:50.606842
*/

//! Choosing how the units of a preorder are shared out. The server works out who gets how many, now and whenever
//! something changes.

use dioxus::prelude::*;
use selkar_backend_client::Backend;
use selkar_preorders::Sharing;
use selkar_ui_shared::{Button, Field, FieldKind, Problem, Weight, use_strings};

use crate::Said;

/// The two ways, and the one in use if there is one. `is_undecided` when somebody still waits to hear.
#[component]
pub(crate) fn SharingOut(
    preorder: (i64, Option<Sharing>),
    is_undecided: bool,
    said: Said,
    onchanged: EventHandler<()>,
) -> Element {
    let texts = &use_strings().selling;
    let backend = use_context::<Backend>();
    let (failure, note) = said;
    let (id, now) = preorder;
    let mut busy = use_signal(|| false);
    let mut is_limited = use_signal(|| now.is_some_and(|now| now.limit.is_some()));
    let limit = use_signal(|| now.and_then(|now| now.limit).unwrap_or(1).to_string());
    let chosen = if is_limited() {
        Sharing::limited(&limit.read())
    } else {
        Some(Sharing { limit: None })
    };
    let is_same = !is_undecided && chosen == now;
    let confirm = move |()| {
        let backend = backend.clone();
        spawn(async move {
            let Some(chosen) = chosen else { return };
            if busy.replace(true) {
                return;
            }
            let done = backend.share_out(id, chosen).await;
            busy.set(false);
            note.call(done.err());
            onchanged.call(());
        });
    };
    rsx! {
        section { class: "card",
            h2 { {texts.share_out} }
            p { {texts.who_shares} }
            div { role: "radiogroup", aria_label: texts.share_out,
                for (way, name) in [(false, texts.as_asked), (true, texts.limited)] {
                    label { key: "{way}", class: "check",
                        input { r#type: "radio", name: "sharing", checked: is_limited() == way, onchange: move |_| is_limited.set(way) }
                        span { {name} }
                    }
                }
            }
            if is_limited() {
                Field { label: texts.limit, kind: FieldKind::Number, value: limit }
            }
            p { class: "soft", {texts.shares_follow} }
            Problem { failure: failure() }
            div { class: "actions",
                Button {
                    label: texts.confirm,
                    weight: Weight::Primary,
                    disabled: busy() || chosen.is_none() || is_same,
                    onclick: confirm,
                }
            }
        }
    }
}
