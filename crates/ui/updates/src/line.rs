/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:43.195553
+ Revised: 	2026/12/27 01:24:16.075553
*/

//! The updates in the settings: the version running, what the last check found, and the choices.

use dioxus::prelude::*;
use jiff::{Timestamp, tz::TimeZone};
use selkar_i18n::{Lang, fill};
use selkar_ui_shared::{Button, Weight, moment_text, use_lang, use_strings};
use selkar_updater::Status;

use crate::run::{Stage, Updates};
use crate::say;

/// The updates' part of the settings.
#[component]
pub fn UpdatesCard() -> Element {
    let updates = Updates::get();
    let words = &use_strings().updates;
    if updates.is_the_stores() {
        return rsx! {};
    }
    rsx! {
        section { class: "card updates",
            h2 { {words.title} }
            if updates.is_release() {
                Choices {}
            } else {
                p { class: "soft", {words.source} }
            }
        }
    }
}

#[component]
fn Choices() -> Element {
    let updates = Updates::get();
    let (lang, words) = (use_lang(), &use_strings().updates);
    let memory = updates.memory.read().clone();
    let stage = updates.stage.read().clone();
    let running = updates.version();
    let said = match &stage {
        Stage::Idle => {
            let checked = memory.checked_at.and_then(|at| when(lang, at));
            let known = updates.trouble.read().clone().or_else(|| updates.found.read().clone());
            let known = known.or_else(|| memory.passed_over(&running).cloned().map(Status::Skipped));
            say::status(words, known.as_ref(), checked.as_deref(), memory.waiting(&running))
        }
        Stage::Checking => words.checking.to_owned(),
        Stage::Downloading(version, step) => say::progress(words, version, *step),
        Stage::Ready(version) => fill(words.waits, &[&version.to_string()]),
    };
    let skipped = memory.skipped.clone();
    let asked = skipped.clone();
    rsx! {
        p { class: "soft", role: "status", {said} }
        label { class: "check",
            input {
                r#type: "checkbox",
                initial_checked: memory.automatic,
                onchange: move |event| updates.remember(|memory| memory.automatic = event.checked()),
            }
            {words.automatic}
        }
        div { class: "actions",
            Button {
                label: words.check,
                weight: Weight::Plain,
                disabled: stage != Stage::Idle,
                onclick: move |()| updates.check(asked.clone()),
            }
            if let Some(version) = skipped {
                button { r#type: "button", class: "link", onclick: move |_| updates.unskip(),
                    {fill(words.unskip, &[&version.to_string()])}
                }
            }
        }
    }
}

/// The moment `at`, in Unix seconds: only the time of day when it was today.
fn when(lang: Lang, at: i64) -> Option<String> {
    let moment = Timestamp::from_second(at).ok()?;
    let zoned = moment.to_zoned(TimeZone::system());
    if zoned.date() == Timestamp::now().to_zoned(TimeZone::system()).date() {
        return Some(format!("{:02}:{:02}", zoned.hour(), zoned.minute()));
    }
    Some(moment_text(lang, moment))
}
