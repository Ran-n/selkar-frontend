/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:33.955519
+ Revised: 	2026/12/24 16:05:14.336888
*/

//! Your shop: applying for one, where the application stands, editing it in place, and its preorders.

use dioxus::prelude::*;
use selkar_accounts::{Failure, Refusal, Vendor, VendorStatus};
use selkar_backend_client::Backend;
use selkar_ui_shared::{
    Area, Button, Field, FieldKind, Loaded, Problem, Trouble, Weight, use_failure, use_loaded, use_remembered,
    use_strings,
};

use crate::one::OwnPreorder;
use crate::preorders::Preorders;

/// The vendor's screen: the shop with its preorders, or one of them. The one that is open is remembered.
#[component]
pub fn ShopScreen() -> Element {
    let texts = use_strings();
    let backend = use_context::<Backend>();
    let vendor = use_loaded(move || {
        let backend = backend.clone();
        async move { backend.my_vendor().await }
    });
    let mut open = use_remembered("selling.open", "");
    let shop = (vendor.value)().flatten();
    let is_approved = shop.as_ref().is_some_and(|shop| shop.status == VendorStatus::Approved);
    let opened = open.read().parse::<i64>().ok().filter(|_| is_approved);
    if let Some(id) = opened {
        return rsx! { OwnPreorder { id, onback: move |()| open.set(String::new()) } };
    }
    rsx! {
        main { class: "page",
            h1 { {texts.selling.shop} }
            Profile { vendor }
            if let Some(shop) = shop.filter(|_| is_approved) {
                Preorders { shop: shop.id, onopen: move |id: i64| open.set(id.to_string()) }
            }
        }
    }
}

/// The shop itself.
#[component]
fn Profile(vendor: Loaded<Option<Vendor>>) -> Element {
    let texts = use_strings();
    let mut editing = use_signal(|| false);
    let mut value = vendor.value;
    let saved = move |new: Vendor| {
        value.set(Some(Some(new)));
        editing.set(false);
    };
    let changed = move |()| {
        editing.set(false);
        vendor.reload.call(());
    };
    rsx! {
        section { class: "card",
            h2 { {texts.your_shop} }
            Trouble { failure: (vendor.failure)(), onretry: vendor.reload }
            match value() {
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
                Ok(vendor) => {
                    // now there is something to be told about
                    selkar_notices::ask();
                    onsaved.call(vendor);
                }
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
