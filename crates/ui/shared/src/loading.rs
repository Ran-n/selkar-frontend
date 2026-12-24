/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:37.739337
+ Revised: 	2026/12/24 15:15:37.739337
*/

//! Asking the server for what a screen shows, and what is shown when it doesn't answer.

use std::future::Future;

use dioxus::prelude::*;
use selkar_accounts::Failure;

use crate::{Button, Problem, Weight, use_failure, use_strings};

/// Something from the server.
pub struct Loaded<T: 'static> {
    /// The last answer; it stays while a newer one is asked for.
    pub value: Signal<Option<T>>,
    /// Why there is no newer one.
    pub failure: Signal<Option<Failure>>,
    /// Asks again.
    pub reload: Callback<()>,
}

impl<T> Clone for Loaded<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Loaded<T> {}

impl<T> PartialEq for Loaded<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

/// Asks with `load` now, and again whenever a signal it reads changes. An older question still unanswered is dropped.
pub fn use_loaded<T, F>(mut load: impl FnMut() -> F + 'static) -> Loaded<T>
where
    T: 'static,
    F: Future<Output = Result<T, Failure>> + 'static,
{
    let (failure, note) = use_failure();
    let mut value = use_signal(|| None);
    let mut resource = use_resource(move || {
        let asked = load();
        async move {
            let answer = asked.await;
            note.call(answer.as_ref().err().copied());
            if let Ok(found) = answer {
                value.set(Some(found));
            }
        }
    });
    let reload = use_callback(move |()| resource.restart());
    Loaded { value, failure, reload }
}

/// What went wrong with loading something, with a way to try again when that can help.
#[component]
pub fn Trouble(failure: Option<Failure>, onretry: Callback<()>) -> Element {
    let texts = use_strings();
    rsx! {
        Problem { failure }
        if failure == Some(Failure::Unreachable) {
            Button { label: texts.retry, weight: Weight::Plain, onclick: move |()| onretry.call(()) }
        }
    }
}
