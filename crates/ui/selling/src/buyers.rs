/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:37.309620
+ Revised: 	2026/12/24 15:36:26.746229
*/

//! Who signed up, and marking many sign-ups collected or cancelling them at once.

use dioxus::prelude::*;
use selkar_backend_client::{Backend, Settle};
use selkar_i18n::fill;
use selkar_preorders::{PreorderStatus, Reservation, ReservationStatus};
use selkar_ui_shared::{Button, Confirm, Problem, Weight, moment_text, use_lang, use_strings};

use crate::Said;

/// The buyer's name.
pub(crate) fn name_of(reservation: &Reservation) -> String {
    let buyer = reservation.buyer_account.whole();
    buyer.map(|buyer| buyer.display_name.clone()).unwrap_or_default()
}

#[component]
pub(crate) fn Buyers(
    preorder: (i64, PreorderStatus),
    reservations: Vec<Reservation>,
    said: Said,
    onchanged: EventHandler<()>,
) -> Element {
    let texts = &use_strings().selling;
    let mut picked = use_signal(Vec::<i64>::new);
    // one that is over can't be collected or cancelled
    let is_over = preorder.1.is_final();
    let live = reservations.iter().filter(|each| !is_over && each.status.is_open());
    let all: Vec<i64> = live.map(|each| each.id).collect();
    let can_pick = !all.is_empty();
    let chosen: Vec<_> = reservations
        .iter()
        .filter(|each| all.contains(&each.id) && picked.read().contains(&each.id))
        .cloned()
        .collect();
    let is_all = chosen.len() == all.len();
    let live = all.clone();
    let done = move |is_done: bool| {
        if is_done {
            picked.set(Vec::new());
        }
        onchanged.call(());
    };
    rsx! {
        section { class: "card",
            h2 { {texts.buyers} }
            if reservations.is_empty() {
                p { class: "soft", {texts.nobody} }
            }
            if can_pick {
                label { class: "check",
                    input {
                        r#type: "checkbox",
                        checked: is_all,
                        onchange: move |_| picked.set(if is_all { Vec::new() } else { all.clone() }),
                    }
                    span { {texts.all_of_them} }
                }
            }
            for reservation in reservations {
                Row { key: "{reservation.id}", can_pick: live.contains(&reservation.id), reservation, picked }
            }
            if can_pick {
                Many { preorder, chosen, said, onchanged: done }
            }
        }
    }
}

#[component]
fn Row(reservation: Reservation, picked: Signal<Vec<i64>>, can_pick: bool) -> Element {
    let texts = use_strings();
    let lang = use_lang();
    let id = reservation.id;
    let name = name_of(&reservation);
    let asks = fill(texts.selling.asks_for, &[&reservation.requested_quantity.to_string()]);
    let is_picked = picked.read().contains(&id);
    let mut pick = move || {
        let mut picked = picked.write();
        match picked.iter().position(|each| *each == id) {
            Some(place) => {
                picked.remove(place);
            }
            None => picked.push(id),
        }
    };
    rsx! {
        article { class: "row tight",
            if can_pick {
                label { class: "check",
                    input { r#type: "checkbox", checked: is_picked, onchange: move |_| pick() }
                    span { {name} }
                }
            } else {
                p { class: "strong", {name} }
            }
            if reservation.had_priority {
                p { class: "good", {texts.selling.priority_mark} }
            }
            p { {asks} " · " span { class: "strong", {texts.preorders.standing(&reservation)} } }
            p { class: "soft", {fill(texts.selling.signed_up_on, &[&moment_text(lang, reservation.created_at)])} }
        }
    }
}

/// The buttons for the sign-ups that are picked.
#[component]
fn Many(
    preorder: (i64, PreorderStatus),
    chosen: Vec<Reservation>,
    said: Said,
    onchanged: EventHandler<bool>,
) -> Element {
    let texts = &use_strings().selling;
    let backend = use_context::<Backend>();
    let (failure, note) = said;
    let (id, status) = preorder;
    let mut busy = use_signal(|| false);
    let mut is_asking = use_signal(|| false);
    let reason = use_signal(String::new);
    let can = |allowed: fn(ReservationStatus) -> bool| {
        !busy() && !chosen.is_empty() && chosen.iter().all(|each| allowed(each.status))
    };
    let can_collect = status == PreorderStatus::Arrived && can(|status| status == ReservationStatus::Granted);
    let can_cancel = can(ReservationStatus::is_open);
    let ids: Vec<i64> = chosen.iter().map(|each| each.id).collect();
    let settle = use_callback(move |(how, ids): (Settle, Vec<i64>)| {
        let backend = backend.clone();
        spawn(async move {
            if busy.replace(true) {
                return;
            }
            let text = if how == Settle::Cancelled {
                reason.peek().clone()
            } else {
                String::new()
            };
            let done = backend.settle(id, (how, &text), &ids).await;
            busy.set(false);
            is_asking.set(false);
            note.call(done.err());
            onchanged.call(done.is_ok());
        });
    });
    let cancelled = ids.clone();
    let answer = move |is_yes: bool| {
        if is_yes {
            settle.call((Settle::Cancelled, cancelled.clone()))
        } else {
            is_asking.set(false)
        }
    };
    rsx! {
        if is_asking() && can_cancel {
            Confirm { question: texts.cancel_some_sure, note: (texts.buyers_note, reason), disabled: busy(), onanswer: answer }
        } else {
            div { class: "actions",
                Button {
                    label: texts.mark_collected,
                    weight: Weight::Primary,
                    disabled: !can_collect,
                    onclick: move |()| settle.call((Settle::Collected, ids.clone())),
                }
                Button {
                    label: texts.cancel_some,
                    weight: Weight::Plain,
                    disabled: !can_cancel,
                    onclick: move |()| is_asking.set(true),
                }
            }
        }
        Problem { failure: failure() }
    }
}
