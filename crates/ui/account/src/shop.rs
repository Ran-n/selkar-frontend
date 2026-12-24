/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 14:19:15.221352
+ Revised: 	2026/12/24 14:19:15.221352
*/

//! Your shop: applying for one, where the application stands, and editing it in place.

use dioxus::prelude::*;
use selkar_accounts::{Failure, Refusal, Vendor, VendorStatus};
use selkar_backend_client::Backend;
use selkar_ui_shared::{Area, Button, Field, FieldKind, Problem, Weight, use_failure, use_strings};

/// The shop's part of the account screen.
#[component]
pub(crate) fn Shop() -> Element {
    let texts = use_strings();
    let backend = use_context::<Backend>();
    let (failure, note) = use_failure();
    let mut vendor = use_signal(|| None::<Option<Vendor>>);
    let mut editing = use_signal(|| false);
    let load = use_callback(move |()| {
        let backend = backend.clone();
        spawn(async move {
            match backend.my_vendor().await {
                Ok(found) => {
                    vendor.set(Some(found));
                    note.call(None);
                }
                Err(reason) => note.call(Some(reason)),
            }
        });
    });
    use_hook(move || load.call(()));
    let saved = move |new: Vendor| {
        vendor.set(Some(Some(new)));
        editing.set(false);
    };
    let changed = move |()| {
        editing.set(false);
        load.call(());
    };
    let is_unreachable = failure() == Some(Failure::Unreachable);
    rsx! {
        section { class: "card",
            h2 { {texts.your_shop} }
            Problem { failure: failure() }
            if is_unreachable {
                Button { label: texts.retry, weight: Weight::Plain, onclick: move |()| load.call(()) }
            }
            match vendor() {
                None => rsx! {},
                Some(shop) if editing() => rsx! {
                    Editor { shop, onsaved: saved, onchanged: changed, oncancel: move |()| editing.set(false) }
                },
                Some(None) => rsx! {
                    p { {texts.shop_pitch} }
                    Button { label: texts.open_shop, weight: Weight::Primary, onclick: move |()| editing.set(true) }
                },
                Some(Some(shop)) => rsx! { Standing { shop, onedit: move |()| editing.set(true) } },
            }
        }
    }
}

#[component]
fn Standing(shop: Vendor, onedit: EventHandler<()>) -> Element {
    let texts = use_strings();
    let (class, status) = match shop.status {
        VendorStatus::Pending => ("chip", texts.pending),
        VendorStatus::Approved => ("chip good", texts.approved),
        VendorStatus::Rejected => ("chip bad", texts.rejected),
        VendorStatus::Suspended => ("chip bad", texts.suspended),
    };
    rsx! {
        p { class: "strong", {shop.name} }
        if !shop.description.is_empty() {
            p { class: "soft lines", {shop.description} }
        }
        p { class, "data-status": "{shop.status:?}", {status} }
        if let Some(note) = shop.status_note {
            p { class: "lines", {note} }
        }
        if shop.status == VendorStatus::Rejected {
            p { class: "soft", {texts.rejected_hint} }
        }
        Button { label: texts.edit, weight: Weight::Plain, onclick: onedit }
    }
}

/// `onchanged` is for a shop that changed elsewhere meanwhile, such as one opened on another device.
#[component]
fn Editor(
    shop: Option<Vendor>,
    onsaved: EventHandler<Vendor>,
    onchanged: EventHandler<()>,
    oncancel: EventHandler<()>,
) -> Element {
    let texts = use_strings();
    let backend = use_context::<Backend>();
    let (failure, note) = use_failure();
    let id = shop.as_ref().map(|shop| shop.id);
    let (old_name, old_description) = shop.map(|shop| (shop.name, shop.description)).unwrap_or_default();
    let name = use_signal(|| old_name);
    let description = use_signal(|| old_description);
    let mut busy = use_signal(|| false);
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let backend = backend.clone();
        async move {
            if busy.replace(true) {
                return;
            }
            let (name, description) = (name.peek().clone(), description.peek().clone());
            let saved = backend.save_vendor(id, &name, &description).await;
            busy.set(false);
            match saved {
                Ok(vendor) => onsaved.call(vendor),
                Err(Failure::Refused(Refusal::Changed)) => onchanged.call(()),
                Err(reason) => note.call(Some(reason)),
            }
        }
    };
    rsx! {
        form { onsubmit: submit,
            Field { label: texts.shop_name, kind: FieldKind::Text, value: name }
            Area { label: texts.shop_description, value: description }
            Problem { failure: failure() }
            div { class: "actions",
                Button {
                    label: if id.is_some() { texts.save } else { texts.apply },
                    weight: Weight::Primary,
                    disabled: busy(),
                }
                Button { label: texts.cancel, weight: Weight::Link, disabled: busy(), onclick: oncancel }
            }
        }
    }
}
