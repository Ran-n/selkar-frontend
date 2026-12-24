//! Which screen the shell shows, and what is on it. The clicks and the typing are tested in a real browser (tests/web).
#![cfg(not(target_arch = "wasm32"))]

use std::sync::Arc;
use std::time::Duration;

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use selkar_accounts::{StoreFailure, TokenStore};
use selkar_backend_client::Backend;
use selkar_i18n::Strings;
use selkar_ui_workspace::{ShellProps, ShellWith};
use serde_json::{Value, json};
use wiremock::matchers::path;
use wiremock::{Mock, MockServer, ResponseTemplate};

/// Picks one of the texts.
type Pick = fn(&Strings) -> &str;

const PATIENCE: Duration = Duration::from_secs(5);

struct Held(Option<&'static str>);

impl TokenStore for Held {
    fn read(&self) -> Result<Option<String>, StoreFailure> {
        Ok(self.0.map(Into::into))
    }

    fn write(&self, _: &str) -> Result<(), StoreFailure> {
        Ok(())
    }

    fn forget(&self) -> Result<(), StoreFailure> {
        Ok(())
    }
}

/// The app's HTML once it shows `wanted`, a text in this computer's language.
async fn screen_with(base: String, token: Option<&'static str>, wanted: Pick) -> String {
    let backend = Backend::at(base, Duration::from_secs(2), Some(Arc::new(Held(token))));
    let mut dom = VirtualDom::new_with_props(ShellWith, ShellProps::builder().backend(backend).build());
    dom.rebuild_in_place();
    let wanted = wanted(selkar_locale::device_language().strings());
    let shown = async {
        loop {
            let html = dioxus_ssr::render(&dom);
            if html.contains(wanted) {
                return html;
            }
            dom.wait_for_work().await;
            dom.render_immediate(&mut NoOpMutations);
        }
    };
    tokio::time::timeout(PATIENCE, shown)
        .await
        .unwrap_or_else(|_| panic!("{wanted:?} never came"))
}

/// A server where someone with `account`'s traits is signed in.
async fn server(account: Value, vendor: Option<Value>) -> MockServer {
    let server = MockServer::start().await;
    let (kind, is_admin) = (&account["kind"], &account["is_admin"]);
    let me = json!({ "id": 7, "email": "a@example.org", "display_name": "Uxía", "kind": kind, "is_admin": is_admin });
    let missing = json!({ "error": { "code": "not_found", "message": "" } });
    let vendor = match vendor {
        Some(vendor) => ResponseTemplate::new(200).set_body_json(vendor),
        None => ResponseTemplate::new(404).set_body_json(missing),
    };
    for (route, reply) in [
        ("/api/v1/me", ResponseTemplate::new(200).set_body_json(me)),
        ("/api/v1/me/vendor", vendor),
    ] {
        Mock::given(path(route)).respond_with(reply).mount(&server).await;
    }
    server
}

#[tokio::test]
async fn nobody_signed_in_sees_the_styled_sign_in_form() {
    let html = screen_with("http://127.0.0.1:1".into(), None, |texts| texts.to_sign_up).await;
    for part in ["<style", "--ground", "<h1>Selkar</h1>", "current-password"] {
        assert!(html.contains(part), "{part} is missing: {html}");
    }
}

#[tokio::test]
async fn without_a_server_a_sign_in_waits_for_a_retry() {
    screen_with("http://127.0.0.1:1".into(), Some("t0ken"), |texts| texts.retry).await;
}

#[tokio::test]
async fn an_account_sees_itself_and_an_offer_to_open_a_shop() {
    let server = server(buyer(), None).await;
    let html = screen_with(server.uri(), Some("t0ken"), |texts| texts.open_shop).await;
    assert!(html.contains("Uxía") && html.contains("a@example.org"), "{html}");
    assert!(!html.contains("<nav") && !html.contains(texts().priority), "{html}");
}

#[tokio::test]
async fn a_priority_account_is_told_and_an_admin_gets_the_way_there() {
    let server = server(json!({ "kind": "priority", "is_admin": true }), None).await;
    let html = screen_with(server.uri(), Some("t0ken"), |texts| texts.priority).await;
    assert!(html.contains("<nav") && html.contains(texts().admin), "{html}");
}

#[tokio::test]
async fn each_standing_of_a_shop_is_shown_with_its_note() {
    let standings: [(&str, Pick); 4] = [
        ("pending", |texts| texts.pending),
        ("approved", |texts| texts.approved),
        ("rejected", |texts| texts.rejected_hint),
        ("suspended", |texts| texts.suspended),
    ];
    for (status, wanted) in standings {
        let shop = json!({
            "id": 3, "name": "A Tenda", "description": "Cartas", "status": status, "status_note": "Porque si"
        });
        let server = server(buyer(), Some(shop)).await;
        let html = screen_with(server.uri(), Some("t0ken"), wanted).await;
        assert!(html.contains("A Tenda") && html.contains("Porque si"), "{html}");
    }
}

fn buyer() -> Value {
    json!({ "kind": "standard", "is_admin": false })
}

fn texts() -> &'static Strings {
    selkar_locale::device_language().strings()
}
