/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:37.104440
+ Revised: 	2026/12/24 16:05:14.162356
*/

//! Your sign-up for one preorder: what came of it, and what you can still do.

use std::future::Future;
use std::pin::Pin;

use dioxus::prelude::*;
use selkar_accounts::{AccountKind, Failure};
use selkar_backend_client::Backend;
use selkar_i18n::{PreorderStrings, fill};
use selkar_preorders::{Preorder, PreorderStatus, Reservation, ReservationStatus};
use selkar_ui_shared::{Button, Confirm, Problem, Weight, use_account, use_failure, use_strings};

use crate::quantity::Quantity;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Act {
    Ask(i32),
    Cancel,
    Decline,
}

type Asked = Pin<Box<dyn Future<Output = Result<Reservation, Failure>>>>;

fn ask(backend: Backend, preorder: i64, act: Act) -> Asked {
    Box::pin(async move {
        match act {
            Act::Ask(quantity) => backend.reserve(preorder, quantity).await,
            Act::Cancel => backend.cancel_sign_up(preorder).await,
            Act::Decline => backend.decline(preorder).await,
        }
    })
}

/// The part of the page about your sign-up.
#[component]
pub fn SignUp(preorder: Preorder, mine: Option<Reservation>, onchanged: EventHandler<()>) -> Element {
    let texts = &use_strings().preorders;
    let backend = use_context::<Backend>();
    let (failure, note) = use_failure();
    let mut busy = use_signal(|| false);
    let id = preorder.id;
    let act = use_callback(move |act: Act| {
        let backend = backend.clone();
        spawn(async move {
            if busy.replace(true) {
                return;
            }
            let done = ask(backend, id, act).await;
            busy.set(false);
            if done.is_ok() && matches!(act, Act::Ask(_)) {
                // now there is something to be told about
                selkar_notices::ask();
            }
            note.call(done.as_ref().err().copied());
            onchanged.call(());
        });
    });
    if preorder.is_own() {
        return rsx! { p { class: "soft", {texts.own} } };
    }
    // a list of one: another state of the sign-up makes new controls, which start from it
    let state = mine
        .as_ref()
        .map(|mine| (mine.id, mine.status, mine.requested_quantity));
    rsx! {
        section { class: "card",
            if let Some(mine) = &mine {
                p { class: "strong", role: "status", {standing(texts, mine)} }
            }
            for state in [state] {
                Controls { key: "{state:?}", preorder: preorder.clone(), mine: mine.clone(), busy: busy(), act }
            }
            Problem { failure: failure() }
        }
    }
}

fn standing(texts: &PreorderStrings, mine: &Reservation) -> String {
    let asked = mine.requested_quantity.to_string();
    let granted = mine.granted_quantity.unwrap_or_default().to_string();
    match mine.status {
        ReservationStatus::Requested => fill(texts.you_asked, &[&asked]),
        ReservationStatus::Granted => fill(texts.you_got, &[&granted, &asked]),
        ReservationStatus::Refused => texts.you_got_none.into(),
        ReservationStatus::Collected => fill(texts.you_have, &[&granted]),
        _ => texts.standing(mine),
    }
}

#[component]
fn Controls(preorder: Preorder, mine: Option<Reservation>, busy: bool, act: Callback<Act>) -> Element {
    let texts = &use_strings().preorders;
    let has_priority = use_account().is_some_and(|account| account.kind == AccountKind::Priority);
    let status = mine.as_ref().map(|mine| mine.status);
    let is_open = preorder.status == PreorderStatus::Open;
    let is_late = has_priority && preorder.status.takes_priority();
    let can_ask = (is_open || is_late) && status != Some(ReservationStatus::Collected);
    let asked = mine.as_ref().map(|mine| mine.requested_quantity);
    let least = mine.as_ref().and_then(|mine| mine.granted_quantity).unwrap_or(1).max(1);
    let quantity = use_signal(|| asked.unwrap_or(least));
    let can_cancel = is_open && status == Some(ReservationStatus::Requested);
    let can_decline = preorder.status == PreorderStatus::Closed && status == Some(ReservationStatus::Granted);
    // once units are granted, a late sign-up asks for more than those
    let has = match status {
        Some(ReservationStatus::Granted) if !is_open => mine.as_ref().and_then(|mine| mine.granted_quantity),
        _ if is_open => asked,
        _ => None,
    };
    let is_same = has == Some(quantity());
    rsx! {
        if is_open {
            p { class: "soft", {texts.how_it_works} }
        } else if can_ask {
            p { class: "good", {texts.priority_late} }
        } else if mine.is_none() {
            p { class: "soft", {texts.too_late} }
        }
        if can_ask {
            Quantity { value: quantity, least, most: preorder.max_per_buyer.max(least) }
        }
        div { class: "actions",
            if can_ask || mine.is_none() {
                Button {
                    label: if mine.is_some() { texts.change } else { texts.sign_me_up },
                    weight: Weight::Primary,
                    disabled: busy || !can_ask || is_same,
                    onclick: move |()| act.call(Act::Ask(quantity())),
                }
            }
            if can_cancel {
                Button { label: texts.cancel_sign_up, weight: Weight::Plain, disabled: busy, onclick: move |()| act.call(Act::Cancel) }
            }
        }
        if can_decline {
            Decline { busy, act }
        }
    }
}

#[component]
fn Decline(busy: bool, act: Callback<Act>) -> Element {
    let texts = &use_strings().preorders;
    let mut is_asking = use_signal(|| false);
    let answer = move |is_yes: bool| {
        is_asking.set(false);
        if is_yes {
            act.call(Act::Decline);
        }
    };
    rsx! {
        if is_asking() {
            Confirm { question: texts.decline_sure, disabled: busy, onanswer: answer }
        } else {
            div { class: "actions",
                Button { label: texts.decline, weight: Weight::Plain, disabled: busy, onclick: move |()| is_asking.set(true) }
            }
        }
    }
}
