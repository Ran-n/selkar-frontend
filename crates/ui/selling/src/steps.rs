/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:37.631417
+ Revised: 	2026/12/24 15:36:27.040109
*/

//! Moving a preorder on. The server says where it can go; what can't be undone is asked first.

use dioxus::prelude::*;
use selkar_backend_client::Backend;
use selkar_preorders::PreorderStatus;
use selkar_ui_shared::{Button, Confirm, Problem, Weight, use_strings};

use crate::Said;

#[component]
pub(crate) fn Steps(
    preorder: (i64, Vec<PreorderStatus>),
    is_undecided: bool,
    said: Said,
    onchanged: EventHandler<()>,
) -> Element {
    let texts = &use_strings().selling;
    let backend = use_context::<Backend>();
    let (failure, note) = said;
    let (id, next) = preorder;
    let mut busy = use_signal(|| false);
    let mut asking = use_signal(|| None::<PreorderStatus>);
    let mut reason = use_signal(String::new);
    let step = use_callback(move |to: PreorderStatus| {
        let backend = backend.clone();
        spawn(async move {
            if busy.replace(true) {
                return;
            }
            // only a move that was asked about has a note
            let text = if to.is_final() {
                reason.peek().clone()
            } else {
                String::new()
            };
            let moved = backend.move_preorder(id, to, &text).await;
            busy.set(false);
            asking.set(None);
            note.call(moved.err());
            onchanged.call(());
        });
    });
    let question = match asking() {
        Some(PreorderStatus::Fulfilled) => texts.sure_fulfilled,
        _ => texts.sure_cancelled,
    };
    let answer = move |is_yes: bool| match asking() {
        Some(to) if is_yes => step.call(to),
        _ => asking.set(None),
    };
    let mut press = move |to: PreorderStatus| {
        if to.is_final() {
            reason.set(String::new());
            asking.set(Some(to))
        } else {
            step.call(to)
        }
    };
    rsx! {
        if asking().is_some() {
            Confirm { question, note: (texts.buyers_note, reason), disabled: busy(), onanswer: answer }
        } else if !next.is_empty() {
            div { class: "actions",
                for to in next {
                    Button {
                        key: "{to.as_str()}",
                        label: texts.step(to),
                        weight: if to == PreorderStatus::Cancelled { Weight::Plain } else { Weight::Primary },
                        // the server refuses to order before every sign-up has its answer
                        disabled: busy() || (is_undecided && to == PreorderStatus::Ordered),
                        onclick: move |()| press(to),
                    }
                }
            }
        }
        Problem { failure: failure() }
    }
}
