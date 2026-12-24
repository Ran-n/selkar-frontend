/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:37.199783
+ Revised: 	2026/12/24 15:36:26.675253
*/

//! Sharing out the units of a closed preorder.

use dioxus::prelude::*;
use selkar_backend_client::Backend;
use selkar_i18n::{SellingStrings, fill};
use selkar_preorders::{Grant, Reservation, ReservationStatus, Room, evenly, in_order, room};
use selkar_ui_shared::{Button, Problem, Weight, use_strings};

use crate::Said;
use crate::buyers::name_of;

/// The sign-ups to decide about, priority first, and a quantity for each.
#[component]
pub(crate) fn Allocation(
    preorder: (i64, Option<i32>),
    held: Vec<Reservation>,
    said: Said,
    onchanged: EventHandler<()>,
) -> Element {
    let texts = &use_strings().selling;
    let backend = use_context::<Backend>();
    let (failure, note) = said;
    let (id, total) = preorder;
    let mut busy = use_signal(|| false);
    // `None` where what is written can't be granted
    let mut units = use_signal(|| start(total, &held).into_iter().map(Some).collect::<Vec<_>>());
    // a suggestion makes new fields, because a field only shows the value it starts with
    let mut round = use_signal(|| 0);
    let mut suggest = move |quantities: Vec<i32>| {
        units.set(quantities.into_iter().map(Some).collect());
        round += 1;
    };
    let written = units.read().iter().copied().collect::<Option<Vec<i32>>>();
    let left = written.as_ref().map(|written| room(total, &held, written));
    let grants: Vec<Grant> = held
        .iter()
        .zip(written.unwrap_or_default())
        .map(|(each, quantity)| Grant {
            reservation: each.id,
            quantity,
        })
        .collect();
    let confirm = move |()| {
        let (backend, grants) = (backend.clone(), grants.clone());
        spawn(async move {
            if busy.replace(true) {
                return;
            }
            let done = backend.allocate(id, &grants).await;
            busy.set(false);
            note.call(done.err());
            onchanged.call(());
        });
    };
    let (orderly, even) = (in_order(total, &held), evenly(total, &held));
    rsx! {
        section { class: "card",
            h2 { {texts.share_out} }
            div { class: "actions",
                Button { label: texts.first_come, weight: Weight::Plain, onclick: move |()| suggest(orderly.clone()) }
                Button { label: texts.evenly, weight: Weight::Plain, onclick: move |()| suggest(even.clone()) }
            }
            for (place, each) in held.into_iter().enumerate() {
                Share {
                    key: "{round}-{each.id}",
                    quantity: units.read()[place],
                    reservation: each,
                    onwrite: move |quantity| units.write()[place] = quantity,
                }
            }
            if let Some(left) = left {
                Left { left }
            }
            Problem { failure: failure() }
            div { class: "actions",
                Button {
                    label: texts.confirm,
                    weight: Weight::Primary,
                    disabled: busy() || !left.is_some_and(Room::fits),
                    onclick: confirm,
                }
            }
        }
    }
}

/// What the fields start with: the grants there are, or a suggestion while anybody waits, so that confirming at once
/// never refuses everyone.
fn start(total: Option<i32>, held: &[Reservation]) -> Vec<i32> {
    if held.iter().any(|each| each.status == ReservationStatus::Requested) {
        return in_order(total, held);
    }
    let grant = |each: &Reservation| each.granted_quantity.unwrap_or(0);
    held.iter().map(grant).collect()
}

#[component]
fn Left(left: Room) -> Element {
    let texts: &SellingStrings = &use_strings().selling;
    let (class, text) = match left {
        Room::Endless => ("soft", texts.no_limit.to_owned()),
        Room::Left(units) => ("strong", fill(texts.units_left, &[&units.to_string()])),
        Room::Over(units) => ("problem", fill(texts.units_over, &[&units.to_string()])),
        Room::Priority(units) => ("strong", fill(texts.over_stock, &[&units.to_string()])),
    };
    rsx! { p { class, role: "status", {text} } }
}

#[component]
fn Share(reservation: Reservation, quantity: Option<i32>, onwrite: EventHandler<Option<i32>>) -> Element {
    let texts = &use_strings().selling;
    let name = name_of(&reservation);
    let asks = fill(texts.asks_for, &[&reservation.requested_quantity.to_string()]);
    let least = reservation.granted_quantity.unwrap_or(0);
    let most = reservation.requested_quantity;
    let limits = least..=most;
    let read = move |text: String| {
        let text = text.trim();
        let number = if text.is_empty() { Some(0) } else { text.parse().ok() };
        number.filter(|number| limits.contains(number))
    };
    rsx! {
        article { class: "row share",
            div {
                p { class: "strong", {name.clone()} }
                p { class: "soft", {asks} }
                if reservation.had_priority {
                    p { class: "good", {texts.priority_mark} }
                }
                if quantity.is_none() {
                    p { class: "problem", role: "status", {fill(texts.units_range, &[&least.to_string(), &most.to_string()])} }
                }
            }
            input {
                aria_label: fill(texts.units_for, &[&name]),
                aria_invalid: quantity.is_none(),
                inputmode: "numeric",
                disabled: reservation.had_priority,
                initial_value: quantity.map(|quantity| quantity.to_string()),
                oninput: move |event| onwrite.call(read(event.value())),
            }
        }
    }
}
