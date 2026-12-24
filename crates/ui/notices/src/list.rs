/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:46:33.672650
+ Revised: 	2026/12/24 16:05:17.578292
*/

//! The list, newest first.

use dioxus::prelude::*;
use selkar_backend_client::Backend;
use selkar_notifications::{Leads, Notification};
use selkar_preorders::Link;
use selkar_ui_shared::{Button, Problem, Trouble, Weight, moment_text, use_failure, use_lang, use_loaded, use_strings};

use crate::choice::OutsideChoice;
use crate::outside::said;
use crate::watch::{Opened, Watch};

/// How many entries the list starts with, and how many more each time.
const STEP: usize = 20;

/// The screen behind the bell.
#[component]
pub fn Notices(watch: Watch, onopen: EventHandler<Opened>) -> Element {
    let texts = use_strings();
    let backend = use_context::<Backend>();
    let mut count = use_signal(|| STEP);
    let ask = backend.clone();
    let list = use_loaded(move || {
        // another number of unread entries means another list
        let _ = watch.unread.read();
        let (backend, count) = (ask.clone(), count());
        async move { backend.notifications(count).await }
    });
    let found = (list.value)();
    let newest = found.iter().flatten().next().map(|entry| entry.id);
    rsx! {
        main { class: "page",
            h1 { {texts.notices.notices} }
            if let Some(newest) = newest.filter(|_| (watch.unread)() > 0) {
                ReadAll { newest, onread: watch.look }
            }
            Trouble { failure: (list.failure)(), onretry: list.reload }
            if let Some(found) = found {
                if found.is_empty() {
                    p { class: "soft", {texts.notices.none} }
                } else {
                    section { class: "card entries",
                        for entry in found.iter().cloned() {
                            Entry { key: "{entry.id}-{entry.read_at.is_some()}", entry, onopen }
                        }
                    }
                }
                if found.len() >= count() {
                    Button { label: texts.preorders.show_more, weight: Weight::Plain, onclick: move |()| count += STEP }
                }
            }
            OutsideChoice {}
        }
    }
}

#[component]
fn ReadAll(newest: i64, onread: Callback<()>) -> Element {
    let texts = &use_strings().notices;
    let backend = use_context::<Backend>();
    let (failure, note) = use_failure();
    let mut busy = use_signal(|| false);
    let read = move |()| {
        let backend = backend.clone();
        spawn(async move {
            if busy.replace(true) {
                return;
            }
            let done = backend.mark_read_through(newest).await;
            busy.set(false);
            note.call(done.err());
            onread.call(());
        });
    };
    rsx! {
        div { class: "actions",
            Button { label: texts.read_all, weight: Weight::Plain, disabled: busy(), onclick: read }
        }
        Problem { failure: failure() }
    }
}

#[component]
fn Entry(entry: Notification, onopen: EventHandler<Opened>) -> Element {
    let texts = use_strings();
    let lang = use_lang();
    let is_new = entry.read_at.is_none();
    let preorder = entry.preorder.as_ref().map(|preorder| match preorder {
        Link::Id(id) => *id,
        Link::Whole(preorder) => preorder.id,
    });
    let opened = (entry.id, entry.kind.leads(), preorder);
    let text = said(texts, &entry);
    rsx! {
        button {
            r#type: "button",
            class: if is_new { "entry new" } else { "entry" },
            "data-kind": entry.kind.as_str(),
            disabled: opened.1 == Leads::Nowhere && !is_new,
            onclick: move |_| onopen.call(opened),
            span { class: "said", {text} }
            if is_new {
                span { class: "chip", {texts.notices.new} }
            }
            span { class: "soft", {moment_text(lang, entry.created_at)} }
        }
    }
}
