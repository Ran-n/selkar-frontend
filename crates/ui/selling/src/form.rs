/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:37.412063
+ Revised: 	2026/12/24 15:15:37.412063
*/

//! Writing a preorder: a new draft, or changing one in place. What is settled in its status is greyed out.

use dioxus::prelude::*;
use jiff::Timestamp;
use selkar_backend_client::Backend;
use selkar_locale::device_zone;
use selkar_preorders::{CURRENCIES, Form, Preorder, PreorderStatus, Term};
use selkar_ui_shared::{Area, Button, Choice, Field, FieldKind, Problem, Weight, use_failure, use_strings};

/// The fields, each with what is written in it.
#[derive(Clone, Copy, PartialEq)]
struct Written {
    title: Signal<String>,
    description: Signal<String>,
    price: Signal<String>,
    currency: Signal<String>,
    total: Signal<String>,
    max_per_buyer: Signal<String>,
    closes_at: Signal<String>,
    expected_on: Signal<String>,
}

fn use_written(form: impl FnOnce() -> Form) -> Written {
    let start = use_hook(|| CopyValue::new(form()));
    let field = |pick: fn(&Form) -> &String| pick(&start.read()).clone();
    Written {
        title: use_signal(|| field(|form| &form.title)),
        description: use_signal(|| field(|form| &form.description)),
        price: use_signal(|| field(|form| &form.price)),
        currency: use_signal(|| field(|form| &form.currency)),
        total: use_signal(|| field(|form| &form.total)),
        max_per_buyer: use_signal(|| field(|form| &form.max_per_buyer)),
        closes_at: use_signal(|| field(|form| &form.closes_at)),
        expected_on: use_signal(|| field(|form| &form.expected_on)),
    }
}

impl Written {
    fn form(self) -> Form {
        Form {
            title: self.title.peek().clone(),
            description: self.description.peek().clone(),
            price: self.price.peek().clone(),
            currency: self.currency.peek().clone(),
            total: self.total.peek().clone(),
            max_per_buyer: self.max_per_buyer.peek().clone(),
            closes_at: self.closes_at.peek().clone(),
            expected_on: self.expected_on.peek().clone(),
        }
    }
}

#[component]
pub(crate) fn PreorderForm(
    before: Option<Preorder>,
    onsaved: EventHandler<Preorder>,
    oncancel: EventHandler<()>,
) -> Element {
    let texts = use_strings();
    let backend = use_context::<Backend>();
    let (failure, note) = use_failure();
    let mut busy = use_signal(|| false);
    let id = before.as_ref().map(|before| before.id);
    let status = before.as_ref().map_or(PreorderStatus::Draft, |before| before.status);
    let written = use_written(|| match &before {
        Some(before) => Form::of(before, &device_zone()),
        None => Form::new(Timestamp::now(), &device_zone()),
    });
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let backend = backend.clone();
        async move {
            let terms = match written.form().terms(status, &device_zone()) {
                Ok(terms) => terms,
                Err(refusal) => return note.call(Some(selkar_accounts::Failure::Refused(refusal))),
            };
            if busy.replace(true) {
                return;
            }
            let saved = backend.save_preorder(id, &terms).await;
            busy.set(false);
            match saved {
                Ok(preorder) => onsaved.call(preorder),
                Err(reason) => note.call(Some(reason)),
            }
        }
    };
    let label = if id.is_some() { texts.save } else { texts.selling.create };
    rsx! {
        form { onsubmit: submit,
            Fields { written, status }
            Problem { failure: failure() }
            div { class: "actions",
                Button { label, weight: Weight::Primary, disabled: busy() }
                Button { label: texts.cancel, weight: Weight::Link, disabled: busy(), onclick: oncancel }
            }
        }
    }
}

#[component]
fn Fields(written: Written, status: PreorderStatus) -> Element {
    let texts = &use_strings().selling;
    let off = |term: Term| !term.is_editable(status);
    let currencies: Vec<_> = CURRENCIES.map(|code| (code, code)).to_vec();
    rsx! {
        Field { label: texts.title, kind: FieldKind::Text, value: written.title, disabled: off(Term::Texts) }
        Area { label: texts.description, value: written.description, disabled: off(Term::Texts) }
        div { class: "pair",
            Field { label: texts.price, kind: FieldKind::Price, value: written.price, disabled: off(Term::Price) }
            Choice { label: texts.currency, options: currencies, value: written.currency, disabled: off(Term::Price) }
        }
        div { class: "pair",
            Field {
                label: texts.total,
                kind: FieldKind::Number,
                value: written.total,
                hint: texts.total_hint,
                disabled: off(Term::Total),
            }
            Field {
                label: texts.max_per_buyer,
                kind: FieldKind::Number,
                value: written.max_per_buyer,
                disabled: off(Term::MaxPerBuyer),
            }
        }
        Field { label: texts.deadline, kind: FieldKind::Moment, value: written.closes_at, disabled: off(Term::Deadline) }
        Field { label: texts.expected_day, kind: FieldKind::Day, value: written.expected_on, disabled: off(Term::Expected) }
    }
}
