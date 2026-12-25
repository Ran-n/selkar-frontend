/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 18:12:31.837406
+ Revised: 	2026/12/25 16:07:40.569324
*/

//! The first screen's HTML in each state and language.
#![cfg(not(target_arch = "wasm32"))]

use dioxus::prelude::*;
use selkar_connection::Connection;
use selkar_device::Choices;
use selkar_i18n::Lang;
use selkar_ui_home::Home;
use selkar_ui_shared::use_device_choices;

#[component]
fn Stage(state: Connection, lang: Lang) -> Element {
    use_device_choices(Choices {
        lang: Some(lang),
        ..Choices::default()
    });
    rsx! { Home { state, onretry: |()| {} } }
}

fn screen(state: Connection, lang: Lang) -> String {
    let mut dom = VirtualDom::new_with_props(Stage, StageProps { state, lang });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn each_state_says_so_and_only_an_unreachable_server_offers_a_retry() {
    for lang in Lang::ALL {
        let texts = lang.strings();
        for (state, label) in [
            (Connection::Checking, texts.checking),
            (Connection::Connected, texts.connected),
            (Connection::Unreachable, "data-state=\"unreachable\""),
        ] {
            let html = screen(state, lang);
            assert!(html.contains(label), "{html}");
            assert_eq!(html.contains("<button"), state == Connection::Unreachable, "{html}");
        }
        assert!(screen(Connection::Unreachable, lang).contains(texts.retry));
    }
}

#[test]
fn the_wheel_turns_only_while_the_server_is_waited_for() {
    for (state, moves) in [
        (Connection::Checking, true),
        (Connection::Connected, false),
        (Connection::Unreachable, false),
    ] {
        let html = screen(state, Lang::English);
        assert!(html.contains(&format!("data-moving={moves}")), "{html}");
    }
}

#[test]
fn a_first_visitor_reads_what_the_app_does() {
    for lang in Lang::ALL {
        let html = screen(Connection::Checking, lang);
        for (name, what) in lang.strings().steps {
            for text in [name, what] {
                assert!(html.contains(&text.replace('\'', "&#39;")), "{text}: {html}");
            }
        }
    }
}
