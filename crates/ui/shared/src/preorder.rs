/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:40.347977
+ Revised: 	2026/12/24 15:15:40.347977
*/

//! What buyers and vendors both see of a preorder: its status, its facts and its history.

use dioxus::prelude::*;
use jiff::Timestamp;
use selkar_i18n::{Lang, fill};
use selkar_locale::device_zone;
use selkar_preorders::{Preorder, PreorderStatus, StatusChange};

use crate::{use_lang, use_strings};

/// A moment as this device's clock and language write it.
#[must_use]
pub fn moment_text(lang: Lang, moment: Timestamp) -> String {
    lang.moment(moment.to_zoned(device_zone()).datetime())
}

/// Where a preorder stands.
#[component]
pub fn StatusChip(status: PreorderStatus) -> Element {
    let texts = use_strings();
    let class = match status {
        PreorderStatus::Open | PreorderStatus::Arrived => "chip good",
        PreorderStatus::Cancelled => "chip bad",
        _ => "chip",
    };
    rsx! { p { class, "data-status": status.as_str(), {texts.preorders.status(status)} } }
}

/// The units asked for, of the total if there is one.
#[component]
pub fn Asked(preorder: Preorder) -> Element {
    let texts = use_strings();
    let asked = preorder.requested_quantity.to_string();
    let text = match preorder.total_quantity {
        Some(total) => fill(texts.preorders.requested_of, &[&asked, &total.to_string()]),
        None => fill(texts.preorders.requested, &[&asked]),
    };
    rsx! { p { {text} } }
}

/// The price, the units, the deadline and the expected day.
#[component]
pub fn Facts(preorder: Preorder) -> Element {
    let texts = &use_strings().preorders;
    let lang = use_lang();
    let price = preorder.unit_price_cents.zip(preorder.currency.clone());
    let price = price.map(|(cents, currency)| fill(texts.price_each, &[&lang.price(cents, &currency)]));
    let closes = (preorder.status == PreorderStatus::Open || preorder.status == PreorderStatus::Draft)
        .then(|| fill(texts.closes, &[&moment_text(lang, preorder.closes_at)]));
    let expected = preorder.expected_on.map(|day| fill(texts.expected, &[&lang.day(day)]));
    let most = fill(texts.at_most, &[&preorder.max_per_buyer.to_string()]);
    rsx! {
        div { class: "facts",
            if let Some(price) = price {
                p { class: "strong", {price} }
            }
            Asked { preorder }
            p { {most} }
            for line in [closes, expected].into_iter().flatten() {
                p { key: "{line}", {line} }
            }
        }
    }
}

/// The past statuses, with the vendor's notes.
#[component]
pub fn History(changes: Vec<StatusChange>) -> Element {
    let texts = &use_strings().preorders;
    let lang = use_lang();
    rsx! {
        if !changes.is_empty() {
            section { class: "card",
                h2 { {texts.history} }
                ol { class: "timeline",
                    for change in changes {
                        li { key: "{change.status.as_str()}",
                            p { class: "strong", {texts.status(change.status)} }
                            p { class: "soft", {moment_text(lang, change.changed_at)} }
                            if let Some(note) = change.note {
                                p { class: "lines", {fill(texts.shop_says, &[&note])} }
                            }
                        }
                    }
                }
            }
        }
    }
}
