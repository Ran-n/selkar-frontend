/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:35.216718
+ Revised: 	2026/12/27 01:24:16.178796
*/

//! Which screen the shell shows, and what is on it. The clicks and the typing are tested in a real browser (tests/web).
#![cfg(not(target_arch = "wasm32"))]

use std::sync::Arc;
use std::time::Duration;

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use selkar_accounts::{StoreFailure, TokenStore};
use selkar_backend_client::Backend;
use selkar_device::{Choices, Theme};
use selkar_i18n::{Lang, Strings};
use selkar_notifications::NotificationKind;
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

/// A device where Galician and the dark look were chosen.
const CHOSEN: Choices = Choices {
    lang: Some(Lang::Galician),
    theme: Theme::Dark,
};

/// The app's HTML once it shows `wanted`, a text in this computer's language.
async fn screen_with(base: String, token: Option<&'static str>, wanted: Pick) -> String {
    room_with("preorders", (base, token), wanted).await
}

/// The same, starting on the screen called `room`.
async fn room_with(room: &str, (base, token): (String, Option<&'static str>), wanted: Pick) -> String {
    let backend = Backend::at(base, Duration::from_secs(2), Some(Arc::new(Held(token))));
    let kept = [("7.room".to_owned(), room.to_owned())].into();
    let props = ShellProps::builder().backend(backend).kept(Some(kept)).build();
    let mut dom = VirtualDom::new_with_props(ShellWith, props);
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
    let me = json!({ "id": 7, "email": "a@example.org", "display_name": "Uxía", "is_admin": account["is_admin"] });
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
    for part in ["<style", "--ground", "aria-label=\"Selkar\"", "current-password"] {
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
    room_with("shop", (server.uri(), Some("t0ken")), |texts| texts.open_shop).await;
    let html = room_with("account", (server.uri(), Some("t0ken")), |texts| texts.sign_out).await;
    assert!(html.contains("Uxía") && html.contains("a@example.org"), "{html}");
    assert!(!html.contains(texts().admin), "{html}");
}

#[tokio::test]
async fn an_admin_gets_the_way_to_their_screen() {
    let server = server(json!({ "is_admin": true }), None).await;
    room_with("account", (server.uri(), Some("t0ken")), |texts| texts.admin).await;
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
        let html = room_with("shop", (server.uri(), Some("t0ken")), wanted).await;
        assert!(html.contains("A Tenda") && html.contains("Porque si"), "{html}");
    }
}

#[tokio::test]
async fn preorders_and_sign_ups_are_listed_with_their_standing() {
    let server = server(buyer(), None).await;
    for (route, file) in [
        (
            "/api/v1/preorders",
            include_str!("../../../../../contract/preorders-expanded.json"),
        ),
        (
            "/api/v1/me/reservations",
            include_str!("../../../../../contract/reservations-with-preorder.json"),
        ),
    ] {
        let reply = ResponseTemplate::new(200).set_body_raw(file, "application/json");
        Mock::given(path(route)).respond_with(reply).mount(&server).await;
    }
    let html = screen_with(server.uri(), Some("t0ken"), |_| "Caixa").await;
    assert!(html.contains("A Tenda") && html.contains("40"), "{html}");
    let html = room_with("sign_ups", (server.uri(), Some("t0ken")), |texts| {
        texts.preorders.waiting
    })
    .await;
    assert!(html.contains(texts().preorders.open), "{html}");
}

#[tokio::test]
async fn the_bell_counts_and_the_list_says_what_happened() {
    let server = server(buyer(), None).await;
    for (route, file) in [
        (
            "/api/v1/me/notifications",
            include_str!("../../../../../contract/notifications.json"),
        ),
        (
            "/api/v1/me/notifications/unread",
            include_str!("../../../../../contract/notifications-unread.json"),
        ),
    ] {
        let reply = ResponseTemplate::new(200).set_body_raw(file, "application/json");
        Mock::given(path(route)).respond_with(reply).mount(&server).await;
    }
    let html = room_with("notices", (server.uri(), Some("t0ken")), |texts| texts.notices.read_all).await;
    for (kind, units) in [
        (NotificationKind::ShareChanged, "2"),
        (NotificationKind::PreorderCancelled, ""),
    ] {
        assert!(html.contains(&texts().notices.said(kind, ("Caixa", units))), "{html}");
    }
    let bell = selkar_i18n::fill(texts().notices.unread, &["2"]);
    assert!(html.contains(&bell), "{html}");
}

#[test]
fn the_choices_of_the_device_hold_before_anyone_signs_in() {
    let backend = Backend::at("http://127.0.0.1:1", PATIENCE, Some(Arc::new(Held(None))));
    let props = ShellProps::builder().backend(backend).device(CHOSEN).build();
    let mut dom = VirtualDom::new_with_props(ShellWith, props);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains(Lang::Galician.strings().checking), "{html}");
    assert!(html.contains("lang=\"gl\""), "{html}");
    assert!(!html.contains("prefers-color-scheme: dark"), "{html}");
}

#[tokio::test]
async fn the_settings_are_only_on_the_account_screen_and_the_language_is_everywhere() {
    let entrance = screen_with("http://127.0.0.1:1".into(), None, |texts| texts.settings.language).await;
    for part in [texts().settings.settings, texts().updates.title, texts().settings.look] {
        assert!(
            !entrance.contains(part),
            "{part} is there without an account: {entrance}"
        );
    }
    let server = server(buyer(), None).await;
    let open = room_with("account", (server.uri(), Some("t0ken")), |texts| texts.sign_out).await;
    for part in [
        texts().settings.look,
        texts().updates.source,
        texts().settings.third_party,
        "Galego",
    ] {
        assert!(open.contains(part), "{part} is missing: {open}");
    }
}

fn buyer() -> Value {
    json!({ "is_admin": false })
}

fn texts() -> &'static Strings {
    selkar_locale::device_language().strings()
}
