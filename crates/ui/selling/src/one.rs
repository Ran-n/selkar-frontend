/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:37.517085
+ Revised: 	2026/12/26 00:30:55.292811
*/

//! One of your preorders: its terms, its next step, sharing out its units, and who signed up.

use dioxus::prelude::*;
use selkar_backend_client::Backend;
use selkar_i18n::fill;
use selkar_preorders::{Preorder, PreorderStatus, Reservation, ReservationStatus, Term};
use selkar_ui_shared::{
    Back, Button, Facts, History, StatusChip, Trouble, Weight, use_failure, use_loaded, use_strings,
};

use crate::buyers::Buyers;
use crate::form::PreorderForm;
use crate::sharing::SharingOut;
use crate::steps::Steps;

#[component]
pub(crate) fn OwnPreorder(id: i64, onback: EventHandler<()>) -> Element {
    let texts = use_strings();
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
    let buyers = use_loaded(move || {
        let backend = backend.clone();
        async move { backend.reservations(id).await }
    });
    let reload = use_callback(move |()| {
        for reload in [preorder.reload, history.reload, buyers.reload] {
            reload.call(());
        }
    });
    let is_undecided = buyers
        .value
        .read()
        .iter()
        .flatten()
        .any(|each| each.status == ReservationStatus::Requested);
    let failure = (preorder.failure)().or((buyers.failure)()).or((history.failure)());
    rsx! {
        main { class: "page",
            div { class: "actions way",
                Back { onback }
                Button { label: texts.preorders.refresh, weight: Weight::Link, onclick: move |()| reload.call(()) }
            }
            Trouble { failure, onretry: reload }
            if let Some(preorder) = (preorder.value)() {
                About { preorder: preorder.clone(), is_undecided, onchanged: reload }
                if let Some(reservations) = (buyers.value)() {
                    SignUps { preorder, reservations, is_undecided, onchanged: reload }
                }
            }
            History { changes: (history.value)().unwrap_or_default() }
        }
    }
}

/// The terms, to read or to change in place, and the next step.
#[component]
fn About(preorder: Preorder, is_undecided: bool, onchanged: EventHandler<()>) -> Element {
    let texts = use_strings();
    let said = use_failure();
    let mut is_editing = use_signal(|| false);
    let saved = move |_: Preorder| {
        is_editing.set(false);
        onchanged.call(());
    };
    let granted = fill(texts.selling.granted_units, &[&preorder.granted_quantity.to_string()]);
    rsx! {
        section { class: "card",
            if is_editing() {
                h1 { {preorder.title.clone()} }
                PreorderForm { before: preorder, onsaved: saved, oncancel: move |()| is_editing.set(false) }
            } else {
                h1 { {preorder.title.clone()} }
                StatusChip { status: preorder.status }
                if !preorder.description.is_empty() {
                    p { class: "lines", {preorder.description.clone()} }
                }
                Facts { preorder: preorder.clone() }
                if !matches!(preorder.status, PreorderStatus::Draft | PreorderStatus::Open) {
                    p { {granted} }
                }
                if Term::Expected.is_editable(preorder.status) {
                    div { class: "actions",
                        Button { label: texts.edit, weight: Weight::Plain, onclick: move |()| is_editing.set(true) }
                    }
                }
                Steps { preorder: (preorder.id, preorder.next_statuses.unwrap_or_default()), is_undecided, said, onchanged }
            }
        }
    }
}

/// Sharing out until the units arrive, and everyone who signed up.
#[component]
fn SignUps(
    preorder: Preorder,
    reservations: Vec<Reservation>,
    is_undecided: bool,
    onchanged: EventHandler<()>,
) -> Element {
    let (shared, settled) = (use_failure(), use_failure());
    let is_early = matches!(preorder.status, PreorderStatus::Closed | PreorderStatus::Ordered);
    let is_sharing = is_early && reservations.iter().any(|each| each.status.is_open());
    // a list of one: another way in use makes new fields, which start from it
    let key = format!("{:?}", preorder.sharing);
    let about = (preorder.id, preorder.sharing);
    rsx! {
        for key in is_sharing.then_some(key) {
            SharingOut { key: "{key}", preorder: about, is_undecided, said: shared, onchanged }
        }
        Buyers { preorder: (preorder.id, preorder.status), reservations, said: settled, onchanged }
    }
}
