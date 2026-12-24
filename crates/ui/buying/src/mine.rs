/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:36.935507
+ Revised: 	2026/12/24 15:36:26.335508
*/

//! Your sign-ups, newest first, with what became of each.

use dioxus::prelude::*;
use selkar_backend_client::Backend;
use selkar_i18n::fill;
use selkar_preorders::Reservation;
use selkar_ui_shared::{Button, StatusChip, Trouble, Weight, use_loaded, use_strings};

use crate::STEP;

/// The list of your sign-ups.
#[component]
pub fn Mine(onopen: EventHandler<i64>) -> Element {
    let texts = use_strings();
    let backend = use_context::<Backend>();
    let mut count = use_signal(|| STEP);
    let list = use_loaded(move || {
        let (backend, count) = (backend.clone(), count());
        async move { backend.my_reservations(count).await }
    });
    rsx! {
        main { class: "page",
            h1 { {texts.preorders.sign_ups} }
            div { class: "actions",
                Button { label: texts.preorders.refresh, weight: Weight::Plain, onclick: move |()| list.reload.call(()) }
            }
            Trouble { failure: (list.failure)(), onretry: list.reload }
            if let Some(found) = (list.value)() {
                if found.is_empty() {
                    p { class: "soft", {texts.preorders.no_sign_ups} }
                }
                for reservation in found.iter().cloned() {
                    Row { key: "{reservation.id}", reservation, onopen }
                }
                if found.len() >= count() {
                    Button { label: texts.preorders.show_more, weight: Weight::Plain, onclick: move |()| count += STEP }
                }
            }
        }
    }
}

#[component]
fn Row(reservation: Reservation, onopen: EventHandler<i64>) -> Element {
    let texts = &use_strings().preorders;
    let standing = texts.standing(&reservation);
    let Some(preorder) = reservation.preorder.whole().cloned() else {
        return rsx! {};
    };
    rsx! {
        article { class: "card",
            h2 {
                button { r#type: "button", class: "title", onclick: move |_| onopen.call(preorder.id), {preorder.title} }
            }
            if let Some(shop) = preorder.vendor.whole() {
                p { class: "soft", {fill(texts.sold_by, &[&shop.name])} }
            }
            p { {fill(texts.asked, &[&reservation.requested_quantity.to_string()])} }
            p { class: "strong", {standing} }
            StatusChip { status: preorder.status }
            if let Some(note) = reservation.note {
                p { class: "lines", {fill(texts.shop_says, &[&note])} }
            }
        }
    }
}
