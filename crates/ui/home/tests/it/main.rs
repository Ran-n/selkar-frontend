/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:48:11.405224
+ Revised: 	2026/12/24 12:48:11.405224
*/

//! The home screen's HTML in each state and language. The clicks are tested in a real browser (tests/web).
#![cfg(not(target_arch = "wasm32"))]

use std::time::Duration;

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use selkar_backend_client::Backend;
use selkar_i18n::Lang;
use selkar_ui_home::Home;
use serde_json::json;
use wiremock::matchers::path;
use wiremock::{Mock, MockServer, ResponseTemplate};

const SOON: Duration = Duration::from_secs(5);

/// What the shell provides, around the screen.
#[component]
fn Stage(base: String, lang: Lang) -> Element {
    use_context_provider(|| Signal::new(lang));
    use_context_provider(|| Backend::at(base, Duration::from_secs(2)));
    rsx! { Home {} }
}

/// The screen before and after the server at `base` was asked.
async fn screens(base: String, lang: Lang) -> (String, String) {
    let mut dom = VirtualDom::new_with_props(Stage, StageProps { base, lang });
    dom.rebuild_in_place();
    let before = dioxus_ssr::render(&dom);
    let mut after = before.clone();
    let settled = async {
        while after == before {
            dom.wait_for_work().await;
            dom.render_immediate(&mut NoOpMutations);
            after = dioxus_ssr::render(&dom);
        }
    };
    tokio::time::timeout(SOON, settled)
        .await
        .expect("the screen changes once the server was asked");
    (before, after)
}

#[tokio::test]
async fn a_working_server_shows_connected_and_no_button() {
    let server = MockServer::start().await;
    let answer = ResponseTemplate::new(200).set_body_json(json!({ "status": "ok" }));
    Mock::given(path("/api/v1/health"))
        .respond_with(answer)
        .mount(&server)
        .await;
    for lang in Lang::ALL {
        let (before, after) = screens(server.uri(), lang).await;
        assert!(before.contains(lang.strings().checking), "{before}");
        assert!(after.contains(lang.strings().connected), "{after}");
        assert!(!after.contains("<button"), "{after}");
    }
}

#[tokio::test]
async fn no_server_says_what_to_do_and_offers_a_retry() {
    for lang in Lang::ALL {
        let (_, after) = screens("http://127.0.0.1:1".into(), lang).await;
        let texts = lang.strings();
        for text in [texts.unreachable_hint, texts.retry] {
            assert!(after.contains(text), "{text:?} is missing: {after}");
        }
        assert!(after.contains(r#"data-state="unreachable""#), "{after}");
    }
}
