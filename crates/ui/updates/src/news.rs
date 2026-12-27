/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:44.907764
+ Revised: 	2026/12/27 01:24:16.101287
*/

//! The message under every screen: a new version, its download, and what came of it.

use dioxus::prelude::*;
use selkar_i18n::fill;
use selkar_ui_shared::{Button, Weight, open_page, use_strings};

use crate::run::{Note, Stage, Updates};
use crate::{closing, say};

/// The updater's message, when it has one.
#[component]
pub fn News() -> Element {
    let updates = Updates::get();
    let words = &use_strings().updates;
    let shown = match updates.stage.read().clone() {
        Stage::Downloading(version, step) => {
            rsx! { Downloading { text: say::progress(words, &version, step) } }
        }
        Stage::Ready(version) => rsx! { Ready { version: version.to_string() } },
        Stage::Idle | Stage::Checking if updates.note.read().is_some() => rsx! { Told {} },
        Stage::Idle | Stage::Checking => rsx! { Offered {} },
    };
    rsx! { {shown} }
}

/// The new version, unless its message was hidden.
#[component]
fn Offered() -> Element {
    let updates = Updates::get();
    let words = &use_strings().updates;
    let hidden = updates.hidden.read().clone();
    let passed_over = updates.passed_over();
    let Some(version) = updates
        .offer()
        .map(|o| o.release.version)
        .filter(|v| Some(v) != hidden.as_ref() && passed_over.as_ref().is_none_or(|passed| v > passed))
    else {
        return rsx! {};
    };
    let name = version.to_string();
    let hide = move |()| {
        let mut hidden = updates.hidden;
        hidden.set(Some(version.clone()));
    };
    rsx! {
        aside { class: "news", role: "status",
            p { {fill(words.available, &[&name])} }
            UpdateButton {}
            div { class: "actions",
                Button { label: words.skip, weight: Weight::Plain, onclick: move |()| updates.skip() }
                Button { label: words.hide, weight: Weight::Link, onclick: hide }
            }
        }
    }
}

/// Starts the update on offer.
#[component]
fn UpdateButton() -> Element {
    let updates = Updates::get();
    let words = &use_strings().updates;
    let label = if cfg!(target_os = "android") {
        words.update_phone
    } else {
        words.update
    };
    rsx! { Button { label, weight: Weight::Primary, onclick: move |()| updates.update() } }
}

#[component]
fn Downloading(text: String) -> Element {
    let updates = Updates::get();
    let words = &use_strings().updates;
    rsx! {
        aside { class: "news", role: "status",
            p { {text} }
            Button { label: words.cancel, weight: Weight::Plain, onclick: move |()| updates.stop() }
        }
    }
}

/// The new version is in place, and starts when this copy closes.
#[component]
fn Ready(version: String) -> Element {
    let words = &use_strings().updates;
    rsx! {
        aside { class: "news", role: "status",
            p { {fill(words.waits, &[&version])} }
            Button { label: words.restart, weight: Weight::Primary, onclick: move |()| closing::restart() }
        }
    }
}

/// What came of an update.
#[component]
fn Told() -> Element {
    let mut updates = Updates::get();
    let words = &use_strings().updates;
    let Some(note) = updates.note.read().clone() else {
        return rsx! {};
    };
    let asks_again = note == Note::Allow;
    let (text, page) = match note {
        Note::Updated => (fill(words.updated, &[&updates.version().to_string()]), None),
        Note::Handed => (words.handed.to_owned(), None),
        Note::Allow => (words.allow.to_owned(), None),
        Note::Failed(version, page, err) => (say::failure(words, &version, &err), Some(page)),
        Note::Stopped(setup) => {
            let log = setup.log.display().to_string();
            (
                fill(words.stopped, &[&setup.version.to_string(), &log]),
                Some(setup.page),
            )
        }
    };
    rsx! {
        aside { class: "news", role: "status",
            p { {text} }
            if asks_again {
                UpdateButton {}
            }
            div { class: "actions",
                if let Some(page) = page {
                    Button { label: words.page, weight: Weight::Plain, onclick: move |()| open_page(&page) }
                }
                Button { label: words.hide, weight: Weight::Link, onclick: move |()| updates.note.set(None) }
            }
        }
    }
}
