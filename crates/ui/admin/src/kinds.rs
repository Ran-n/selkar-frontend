/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 14:19:15.309417
+ Revised: 	2026/12/25 17:58:49.736408
*/

//! Finding an account by its email, and giving it priority or taking it away.

use dioxus::prelude::*;
use selkar_accounts::{AccountKind, WholeAccount};
use selkar_backend_client::Backend;
use selkar_ui_shared::{Button, Field, FieldKind, Problem, Weight, use_failure, use_strings};

#[component]
pub(crate) fn Kinds() -> Element {
    let texts = use_strings();
    let backend = use_context::<Backend>();
    let (failure, note) = use_failure();
    let email = use_signal(String::new);
    let mut found = use_signal(|| None::<Option<WholeAccount>>);
    let mut busy = use_signal(|| false);
    let find = move |event: FormEvent| {
        event.prevent_default();
        let backend = backend.clone();
        async move {
            busy.set(true);
            let wanted = email.peek().clone();
            let answer = backend.find_account(&wanted).await;
            busy.set(false);
            note.call(answer.as_ref().err().copied());
            found.set(answer.ok());
        }
    };
    rsx! {
        section { class: "card",
            h2 { {texts.account_types} }
            form { onsubmit: find,
                Field { label: texts.email, kind: FieldKind::Email, value: email }
                Button { label: texts.find, weight: Weight::Plain, disabled: busy() }
            }
            Problem { failure: failure() }
            if found() == Some(None) {
                p { class: "soft", role: "status", {texts.no_account} }
            }
            // a list of one: its key makes a new row for another account, so a late answer about the last one is dropped
            for whole in found().flatten() {
                Kind {
                    key: "{whole.account.id}",
                    whole,
                    onchanged: move |account| found.set(Some(Some(account))),
                }
            }
        }
    }
}

#[component]
fn Kind(whole: WholeAccount, onchanged: EventHandler<WholeAccount>) -> Element {
    let texts = use_strings();
    let backend = use_context::<Backend>();
    let (failure, note) = use_failure();
    let mut busy = use_signal(|| false);
    let WholeAccount { account, kind } = whole;
    let (id, other) = (account.id, kind.other());
    let change = move |()| {
        let backend = backend.clone();
        spawn(async move {
            busy.set(true);
            let changed = backend.set_kind(id, other).await;
            busy.set(false);
            note.call(changed.as_ref().err().copied());
            if let Ok(account) = changed {
                onchanged.call(account);
            }
        });
    };
    let (class, name, action) = match kind {
        AccountKind::Standard => ("chip", texts.is_standard, texts.give_priority),
        AccountKind::Priority => ("chip good", texts.is_priority, texts.take_priority),
    };
    rsx! {
        article { class: "row",
            p { class: "strong", {account.display_name} }
            p { class: "soft", {account.email} }
            p { class, role: "status", {name} }
            Problem { failure: failure() }
            Button { label: action, weight: Weight::Plain, disabled: busy(), onclick: change }
        }
    }
}
