/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:37.565789
+ Revised: 	2026/12/25 17:58:50.055019
*/

//! Your preorders: a filter by status that is remembered, one row each, and a new draft in place.

use dioxus::prelude::*;
use selkar_backend_client::{Backend, Wanted};
use selkar_i18n::fill;
use selkar_preorders::{Preorder, PreorderStatus};
use selkar_ui_shared::{
    Button, Choice, StatusChip, Trouble, Weight, moment_text, use_lang, use_loaded, use_remembered, use_strings,
};

use crate::form::PreorderForm;

/// How many rows the list starts with, and how many more each time.
const STEP: usize = 20;

#[component]
pub(crate) fn Preorders(shop: i64, onopen: EventHandler<i64>) -> Element {
    let texts = use_strings();
    let backend = use_context::<Backend>();
    let status = use_remembered("selling.status", "");
    let mut count = use_signal(|| STEP);
    let mut is_writing = use_signal(|| false);
    let list = use_loaded(move || {
        let wanted = Wanted {
            statuses: PreorderStatus::parse(&status.read()).into_iter().collect(),
            can_sign_up: false,
            vendor: Some(shop),
            search: String::new(),
        };
        let (backend, count) = (backend.clone(), count());
        async move { backend.preorders(&wanted, count).await }
    });
    let mut options = vec![("", texts.selling.all)];
    options.extend(PreorderStatus::ALL.map(|status| (status.as_str(), texts.preorders.status(status))));
    rsx! {
        section { class: "card",
            h2 { {texts.selling.your_preorders} }
            if is_writing() {
                PreorderForm {
                    onsaved: move |made: Preorder| onopen.call(made.id),
                    oncancel: move |()| is_writing.set(false),
                }
            } else {
                Button { label: texts.selling.new_preorder, weight: Weight::Primary, onclick: move |()| is_writing.set(true) }
            }
            Choice { label: texts.selling.show, options, value: status }
            Trouble { failure: (list.failure)(), onretry: list.reload }
            if let Some(found) = (list.value)() {
                if found.is_empty() {
                    p { class: "soft", {texts.selling.none_yours} }
                }
                for preorder in found.iter().cloned() {
                    Row { key: "{preorder.id}", preorder, onopen }
                }
                if found.len() >= count() {
                    Button { label: texts.preorders.show_more, weight: Weight::Plain, onclick: move |()| count += STEP }
                }
            }
        }
    }
}

#[component]
fn Row(preorder: Preorder, onopen: EventHandler<i64>) -> Element {
    let texts = &use_strings().preorders;
    let lang = use_lang();
    let id = preorder.id;
    let asked = preorder.requested_quantity;
    let units = preorder
        .total_quantity
        .map_or_else(|| asked.to_string(), |total| format!("{asked} / {total}"));
    let is_coming = matches!(preorder.status, PreorderStatus::Draft | PreorderStatus::Open);
    let closes = is_coming.then(|| fill(texts.closes, &[&moment_text(lang, preorder.closes_at)]));
    let expected = preorder.expected_on.map(|day| fill(texts.expected, &[&lang.day(day)]));
    rsx! {
        article { class: "row",
            h3 {
                button { r#type: "button", class: "title", onclick: move |_| onopen.call(id), {preorder.title} }
            }
            div { class: "actions",
                StatusChip { status: preorder.status }
                p { class: "strong units", {units} }
            }
            for line in [closes, expected].into_iter().flatten() {
                p { key: "{line}", class: "soft", {line} }
            }
        }
    }
}
