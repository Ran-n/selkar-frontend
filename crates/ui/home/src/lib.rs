/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:07:47.709343
+ Revised: 	2026/12/26 00:30:55.202724
*/

//! The screen shown until the server has answered: what the app is, and what to do when it can't be reached.

use dioxus::prelude::*;
use selkar_connection::Connection;
use selkar_ui_shared::{Button, Entrance, Weight, use_strings};

/// The first screen, with the state of the connection. The settings are `children`.
#[component]
pub fn Home(state: Connection, onretry: EventHandler<()>, children: Element) -> Element {
    let texts = use_strings();
    let (name, label) = match state {
        Connection::Checking => ("checking", texts.checking),
        Connection::Connected => ("connected", texts.connected),
        Connection::Unreachable => ("unreachable", texts.unreachable),
    };
    rsx! {
        Entrance { moving: state == Connection::Checking, settings: children,
            section { class: "connection", "data-state": name, role: "status",
                p { class: "state", {label} }
                if state == Connection::Unreachable {
                    p { class: "soft", {texts.unreachable_hint} }
                    Button { label: texts.retry, weight: Weight::Primary, onclick: onretry }
                }
            }
        }
    }
}
