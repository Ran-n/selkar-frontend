/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:36.833265
+ Revised: 	2026/12/24 15:36:26.036353
*/

//! The open preorders, with a search and a filter by shop. Both are remembered.

use dioxus::prelude::*;
use selkar_accounts::AccountKind;
use selkar_backend_client::{Backend, Wanted};
use selkar_i18n::fill;
use selkar_preorders::{Preorder, PreorderStatus};
use selkar_ui_shared::{
    Asked, Button, Field, FieldKind, StatusChip, Trouble, Weight, moment_text, use_account, use_lang, use_loaded,
    use_remembered, use_strings,
};

use crate::STEP;

/// The preorders one can sign up for: the open ones, and with priority also those that closed.
#[component]
pub fn Browse(onopen: EventHandler<i64>) -> Element {
    let texts = use_strings();
    let backend = use_context::<Backend>();
    let mut search = use_remembered("browse.search", "");
    // the shop's number and its name
    let mut shop = use_remembered("browse.shop", "");
    let written = use_signal(|| search.peek().clone());
    let mut count = use_signal(|| STEP);
    let has_priority = use_account().is_some_and(|account| account.kind == AccountKind::Priority);
    let list = use_loaded(move || {
        let can_join =
            |status: &PreorderStatus| *status == PreorderStatus::Open || (has_priority && status.takes_priority());
        let wanted = Wanted {
            statuses: PreorderStatus::ALL.into_iter().filter(can_join).collect(),
            vendor: shop.read().split_once(' ').and_then(|(id, _)| id.parse().ok()),
            search: search(),
        };
        let (backend, count) = (backend.clone(), count());
        async move { backend.preorders(&wanted, count).await }
    });
    let find = move |event: FormEvent| {
        event.prevent_default();
        count.set(STEP);
        search.set(written());
    };
    let shop_name = shop.read().split_once(' ').map(|(_, name)| name.to_owned());
    rsx! {
        main { class: "page",
            h1 { {texts.preorders.preorders} }
            form { class: "search", role: "search", onsubmit: find,
                Field { label: texts.preorders.search, kind: FieldKind::Search, value: written }
                Button { label: texts.find, weight: Weight::Plain }
            }
            if let Some(name) = shop_name {
                div { class: "actions",
                    p { class: "chip", {fill(texts.preorders.only_from, &[&name])} }
                    Button {
                        label: texts.preorders.remove_filter,
                        weight: Weight::Link,
                        onclick: move |()| shop.set(String::new()),
                    }
                }
            }
            Trouble { failure: (list.failure)(), onretry: list.reload }
            if let Some(found) = (list.value)() {
                if found.is_empty() {
                    p { class: "soft", {texts.preorders.none_open} }
                }
                for preorder in found.iter().cloned() {
                    Card { key: "{preorder.id}", preorder, onopen, onshop: move |only| shop.set(only) }
                }
                if found.len() >= count() {
                    Button { label: texts.preorders.show_more, weight: Weight::Plain, onclick: move |()| count += STEP }
                }
            }
        }
    }
}

#[component]
fn Card(preorder: Preorder, onopen: EventHandler<i64>, onshop: EventHandler<String>) -> Element {
    let texts = &use_strings().preorders;
    let lang = use_lang();
    let id = preorder.id;
    let price = preorder.unit_price_cents.zip(preorder.currency.as_deref());
    let price = price.map(|(cents, currency)| lang.price(cents, currency));
    let is_open = preorder.status == PreorderStatus::Open;
    let status = preorder.status;
    let closes = is_open.then(|| fill(texts.closes, &[&moment_text(lang, preorder.closes_at)]));
    let shop = preorder.vendor.whole().cloned();
    rsx! {
        article { class: "card",
            h2 {
                button { r#type: "button", class: "title", onclick: move |_| onopen.call(id), {preorder.title.clone()} }
            }
            if let Some(shop) = shop {
                button {
                    r#type: "button",
                    class: "small",
                    onclick: move |_| onshop.call(format!("{} {}", shop.id, shop.name)),
                    {fill(texts.sold_by, &[&shop.name])}
                }
            }
            if let Some(price) = price {
                p { class: "strong", {price} }
            }
            Asked { preorder }
            if let Some(closes) = closes {
                p { class: "soft", {closes} }
            } else {
                StatusChip { status }
            }
        }
    }
}
