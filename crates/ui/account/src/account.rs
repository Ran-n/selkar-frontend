//! Your account: who you are, your shop, and signing out.

use dioxus::prelude::*;
use selkar_accounts::AccountKind;
use selkar_backend_client::Backend;
use selkar_ui_shared::{Button, Problem, SignedIn, Weight, use_account, use_failure, use_signed_in, use_strings};

use crate::shop::Shop;

/// The account screen.
#[component]
pub fn AccountScreen() -> Element {
    let texts = use_strings();
    let Some(account) = use_account() else { return rsx! {} };
    rsx! {
        main { class: "page",
            h1 { {texts.account} }
            section { class: "card",
                h2 { {account.display_name} }
                p { class: "soft", {account.email} }
                if account.kind == AccountKind::Priority {
                    p { class: "good", {texts.priority} }
                }
            }
            Shop {}
            SignOut {}
        }
    }
}

#[component]
fn SignOut() -> Element {
    let texts = use_strings();
    let backend = use_context::<Backend>();
    let mut signed_in = use_signed_in();
    let (failure, note) = use_failure();
    let mut busy = use_signal(|| false);
    let leave = use_callback(move |everywhere: bool| {
        let backend = backend.clone();
        spawn(async move {
            busy.set(true);
            let done = if everywhere {
                backend.sign_out_everywhere().await
            } else {
                backend.sign_out().await
            };
            busy.set(false);
            match done {
                Ok(()) => signed_in.set(SignedIn::Nobody(false)),
                Err(reason) => note.call(Some(reason)),
            }
        });
    });
    rsx! {
        div { class: "actions",
            Button { label: texts.sign_out, weight: Weight::Plain, disabled: busy(), onclick: move |()| leave.call(false) }
            Button {
                label: texts.sign_out_everywhere,
                weight: Weight::Link,
                disabled: busy(),
                onclick: move |()| leave.call(true),
            }
        }
        Problem { failure: failure() }
    }
}
