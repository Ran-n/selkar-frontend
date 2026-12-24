/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:36.992770
+ Revised: 	2026/12/24 15:15:36.992770
*/

//! One preorder: what it is, your sign-up, and what has happened so far.

use dioxus::prelude::*;
use selkar_backend_client::Backend;
use selkar_i18n::fill;
use selkar_ui_shared::{Button, Facts, History, StatusChip, Trouble, Weight, use_loaded, use_strings};

use crate::sign_up::SignUp;

/// The page of the preorder numbered `id`.
#[component]
pub fn PreorderPage(id: i64, onback: EventHandler<()>) -> Element {
    let texts = &use_strings().preorders;
    let backend = use_context::<Backend>();
    let ask = backend.clone();
    let preorder = use_loaded(move || {
        let backend = ask.clone();
        async move { backend.preorder(id).await }
    });
    let ask = backend.clone();
    let history = use_loaded(move || {
        let backend = ask.clone();
        async move { backend.preorder_history(id).await }
    });
    let mine = use_loaded(move || {
        let backend = backend.clone();
        async move { backend.my_reservation(id).await }
    });
    let reload = use_callback(move |()| {
        for reload in [preorder.reload, history.reload, mine.reload] {
            reload.call(());
        }
    });
    let failure = (preorder.failure)().or((mine.failure)()).or((history.failure)());
    rsx! {
        main { class: "page",
            div { class: "actions way",
                Button { label: texts.back, weight: Weight::Link, onclick: onback }
            }
            Trouble { failure, onretry: reload }
            if let Some(preorder) = (preorder.value)() {
                section { class: "card",
                    h1 { {preorder.title.clone()} }
                    if let Some(shop) = preorder.vendor.whole() {
                        p { class: "soft", {fill(texts.sold_by, &[&shop.name])} }
                    }
                    StatusChip { status: preorder.status }
                    if !preorder.description.is_empty() {
                        p { class: "lines", {preorder.description.clone()} }
                    }
                    Facts { preorder: preorder.clone() }
                }
                if let Some(mine) = (mine.value)() {
                    SignUp { preorder, mine, onchanged: reload }
                }
            }
            History { changes: (history.value)().unwrap_or_default() }
        }
    }
}
