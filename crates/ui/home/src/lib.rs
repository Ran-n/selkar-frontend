/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:11.689836
+ Revised: 	2026/12/24 12:22:11.689836
*/

//! The home screen: what the app is, and whether it can reach the server.

use dioxus::prelude::*;
use selkar_backend_client::Backend;
use selkar_connection::Connection;
use selkar_ui_shared::{PrimaryButton, use_strings};

/// The home screen. It reads the [`Backend`] the shell provides.
#[component]
pub fn Home() -> Element {
    let texts = use_strings();
    let backend = use_context::<Backend>();
    let mut asked = use_resource(move || {
        let backend = backend.clone();
        async move { backend.connection().await }
    });
    // While a retry runs the resource still holds the old answer, so its state decides first.
    let state = match *asked.state().read() {
        UseResourceState::Ready => asked.read().unwrap_or_default(),
        _ => Connection::Checking,
    };
    rsx! {
        main { class: "home",
            header {
                h1 { "Selkar" }
                p { class: "tagline", {texts.tagline} }
            }
            ConnectionCard { state, onretry: move |()| asked.restart() }
        }
    }
}

#[component]
fn ConnectionCard(state: Connection, onretry: EventHandler<()>) -> Element {
    let texts = use_strings();
    let (name, label) = match state {
        Connection::Checking => ("checking", texts.checking),
        Connection::Connected => ("connected", texts.connected),
        Connection::Unreachable => ("unreachable", texts.unreachable),
    };
    rsx! {
        section { class: "connection", "data-state": name, role: "status",
            p { class: "state", {label} }
            if state == Connection::Unreachable {
                p { class: "hint", {texts.unreachable_hint} }
                PrimaryButton { label: texts.retry, disabled: false, onclick: onretry }
            }
        }
    }
}
