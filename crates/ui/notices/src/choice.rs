/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:46:33.466009
+ Revised: 	2026/12/24 16:05:17.405387
*/

//! Which kinds are told outside the app too. The list always has every one.

use dioxus::prelude::*;
use selkar_backend_client::Backend;
use selkar_notifications::{Leads, NotificationKind};
use selkar_ui_shared::{Problem, Trouble, use_account, use_failure, use_loaded, use_strings};

/// The choice, folded away until it is wanted.
#[component]
pub(crate) fn OutsideChoice() -> Element {
    let texts = &use_strings().notices;
    let backend = use_context::<Backend>();
    let is_admin = use_account().is_some_and(|account| account.is_admin);
    let ask = backend.clone();
    let muted = use_loaded(move || {
        let backend = ask.clone();
        async move { backend.push_opt_outs().await }
    });
    let shop = use_loaded(move || {
        let backend = backend.clone();
        async move { backend.my_vendor().await }
    });
    let has_shop = matches!(*shop.value.read(), Some(Some(_)));
    let kinds = NotificationKind::ALL
        .into_iter()
        .filter(move |kind| match kind.leads() {
            Leads::SignUp => true,
            Leads::OwnPreorder | Leads::Shop => has_shop,
            Leads::Admin => is_admin,
            Leads::Nowhere => false,
        });
    rsx! {
        details { class: "card",
            summary { {texts.push_heading} }
            p { class: "soft", {texts.push_hint} }
            Trouble { failure: (muted.failure)(), onretry: muted.reload }
            if (muted.value)().is_some() {
                Switches { kinds: kinds.collect::<Vec<_>>(), muted: muted.value }
            }
        }
    }
}

#[component]
fn Switches(kinds: Vec<NotificationKind>, muted: Signal<Option<Vec<NotificationKind>>>) -> Element {
    let texts = &use_strings().notices;
    let backend = use_context::<Backend>();
    let (failure, note) = use_failure();
    let mut busy = use_signal(|| false);
    let turn = use_callback(move |kind: NotificationKind| {
        let backend = backend.clone();
        spawn(async move {
            if busy.replace(true) {
                return;
            }
            let mut wanted = muted.peek().clone().unwrap_or_default();
            let before = wanted.len();
            wanted.retain(|each| *each != kind);
            if wanted.len() == before {
                wanted.push(kind);
            }
            match backend.set_push_opt_outs(wanted).await {
                Ok(kept) => {
                    muted.set(Some(kept));
                    note.call(None);
                }
                Err(reason) => note.call(Some(reason)),
            }
            busy.set(false);
        });
    });
    let is_on = |kind: &NotificationKind| !muted.read().iter().flatten().any(|each| each == kind);
    rsx! {
        div {
            for kind in kinds {
                label { key: "{kind.as_str()}", class: "check",
                    input { r#type: "checkbox", checked: is_on(&kind), disabled: busy(), onchange: move |_| turn.call(kind) }
                    span { {texts.name(kind)} }
                }
            }
        }
        Problem { failure: failure() }
    }
}
