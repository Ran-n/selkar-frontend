//! The screen shown until the server has answered: what the app is, and what to do when it can't be reached.

use dioxus::prelude::*;
use selkar_connection::Connection;
use selkar_ui_shared::{Button, Weight, use_strings};

/// The first screen, with the state of the connection.
#[component]
pub fn Home(state: Connection, onretry: EventHandler<()>) -> Element {
    let texts = use_strings();
    let (name, label) = match state {
        Connection::Checking => ("checking", texts.checking),
        Connection::Connected => ("connected", texts.connected),
        Connection::Unreachable => ("unreachable", texts.unreachable),
    };
    rsx! {
        main { class: "middle",
            header {
                h1 { "Selkar" }
                p { class: "tagline", {texts.tagline} }
            }
            section { class: "card connection", "data-state": name, role: "status",
                p { class: "state", {label} }
                if state == Connection::Unreachable {
                    p { class: "soft", {texts.unreachable_hint} }
                    Button { label: texts.retry, weight: Weight::Primary, onclick: onretry }
                }
            }
        }
    }
}
