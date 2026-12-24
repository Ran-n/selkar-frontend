/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 14:19:15.390683
+ Revised: 	2026/12/24 14:19:15.390683
*/

//! The shops waiting for a decision.

use dioxus::prelude::*;
use selkar_accounts::{Failure, Vendor, VendorStatus};
use selkar_backend_client::Backend;
use selkar_ui_shared::{Button, Field, FieldKind, Problem, Weight, use_failure, use_strings};

#[component]
pub(crate) fn Waiting() -> Element {
    let texts = use_strings();
    let backend = use_context::<Backend>();
    let (failure, note) = use_failure();
    let mut shops = use_signal(|| None::<Vec<Vendor>>);
    let load = use_callback(move |()| {
        let backend = backend.clone();
        spawn(async move {
            match backend.waiting_vendors().await {
                Ok(found) => {
                    shops.set(Some(found));
                    note.call(None);
                }
                Err(reason) => note.call(Some(reason)),
            }
        });
    });
    use_hook(move || load.call(()));
    let mut decided = move |id: i64| {
        if let Some(shops) = shops.write().as_mut() {
            shops.retain(|shop| shop.id != id);
        }
        // the list holds at most 100, so more can be waiting
        if shops.peek().as_ref().is_some_and(Vec::is_empty) {
            load.call(());
        }
    };
    let is_unreachable = failure() == Some(Failure::Unreachable);
    rsx! {
        section { class: "card",
            h2 { {texts.waiting_shops} }
            Problem { failure: failure() }
            if is_unreachable {
                Button { label: texts.retry, weight: Weight::Plain, onclick: move |()| load.call(()) }
            }
            if let Some(shops) = shops() {
                if shops.is_empty() {
                    p { class: "soft", {texts.no_waiting_shops} }
                }
                for shop in shops {
                    Decision { key: "{shop.id}", shop: shop.clone(), ondecided: move |()| decided(shop.id) }
                }
            }
        }
    }
}

#[component]
fn Decision(shop: Vendor, ondecided: EventHandler<()>) -> Element {
    let texts = use_strings();
    let backend = use_context::<Backend>();
    let (failure, note) = use_failure();
    let reason = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let id = shop.id;
    let decide = use_callback(move |status: VendorStatus| {
        let backend = backend.clone();
        spawn(async move {
            busy.set(true);
            let text = reason.peek().clone();
            let done = backend.decide(id, status, &text).await;
            busy.set(false);
            match done {
                Ok(_) => ondecided.call(()),
                Err(failure) => note.call(Some(failure)),
            }
        });
    });
    rsx! {
        article { class: "row",
            p { class: "strong", {shop.name} }
            if !shop.description.is_empty() {
                p { class: "soft lines", {shop.description} }
            }
            Field { label: texts.note, kind: FieldKind::Text, value: reason }
            Problem { failure: failure() }
            div { class: "actions",
                Button {
                    label: texts.approve,
                    weight: Weight::Primary,
                    disabled: busy(),
                    onclick: move |()| decide.call(VendorStatus::Approved),
                }
                Button {
                    label: texts.reject,
                    weight: Weight::Plain,
                    disabled: busy(),
                    onclick: move |()| decide.call(VendorStatus::Rejected),
                }
            }
        }
    }
}
