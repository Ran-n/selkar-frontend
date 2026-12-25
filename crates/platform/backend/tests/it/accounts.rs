/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 14:19:14.971844
+ Revised: 	2026/12/25 17:58:49.487604
*/

//! Signing in and out, and where the token goes.

use std::sync::Arc;

use selkar_accounts::{AccountKind, Failure, Refusal};
use selkar_backend_client::Backend;
use serde_json::json;
use wiremock::matchers::{body_json, body_partial_json, header, query_param};
use wiremock::{MockServer, ResponseTemplate};

use crate::support::{Memory, SHORT, answer, app, contract, error, on, signed_in, someone};

const EMAIL: &str = "someone@example.org";
const PASSWORD: &str = "correct horse battery";

/// A server where `t0ken` is signed in and `PASSWORD` gives it.
async fn server() -> MockServer {
    let server = MockServer::start().await;
    let me = on("GET /me").and(header("Authorization", "Bearer t0ken"));
    me.respond_with(answer(200, someone())).mount(&server).await;
    on("GET /me")
        .respond_with(error(401, "signed_out"))
        .with_priority(9)
        .mount(&server)
        .await;
    let body = json!({ "email": EMAIL, "password": PASSWORD, "keep": "token" });
    let sign_in = on("POST /sessions").and(body_json(body));
    sign_in
        .respond_with(answer(201, signed_in(Some("t0ken"))))
        .mount(&server)
        .await;
    on("POST /sessions")
        .respond_with(error(401, "wrong_credentials"))
        .with_priority(9)
        .mount(&server)
        .await;
    server
}

#[tokio::test]
async fn signing_in_keeps_the_token_for_the_next_run() {
    let (server, store) = (server().await, Arc::new(Memory::default()));
    let account = app(&server, &store).sign_in(EMAIL, PASSWORD).await.unwrap();
    assert_eq!(account.id, 1);
    assert_eq!(store.now().as_deref(), Some("t0ken"));
    assert_eq!(app(&server, &store).resume().await, Ok(Some(account)));
}

#[tokio::test]
async fn a_wrong_password_keeps_nothing() {
    let (server, store) = (server().await, Arc::new(Memory::default()));
    let refused = app(&server, &store).sign_in(EMAIL, "wrong").await;
    assert_eq!(refused, Err(Failure::Refused(Refusal::WrongCredentials)));
    assert_eq!(store.now(), None);
}

#[tokio::test]
async fn an_ended_sign_in_is_forgotten() {
    let (server, store) = (server().await, Memory::with("old"));
    assert_eq!(app(&server, &store).resume().await, Ok(None));
    assert_eq!(store.now(), None);
}

#[tokio::test]
async fn without_a_server_the_token_stays() {
    let store = Memory::with("t0ken");
    let nobody = Backend::at("http://127.0.0.1:1", SHORT, Some(store.clone()));
    assert_eq!(nobody.resume().await, Err(Failure::Unreachable));
    assert_eq!(store.now().as_deref(), Some("t0ken"));
}

#[tokio::test]
async fn without_a_token_nobody_is_asked() {
    let nobody = Backend::at("http://127.0.0.1:1", SHORT, Some(Arc::new(Memory::default())));
    assert_eq!(nobody.resume().await, Ok(None));
}

#[tokio::test]
async fn a_broken_store_still_lets_the_person_in() {
    let (server, store) = (
        server().await,
        Arc::new(Memory {
            is_broken: true,
            ..Memory::default()
        }),
    );
    let backend = app(&server, &store);
    assert_eq!(backend.resume().await, Ok(None));
    assert!(backend.sign_in(EMAIL, PASSWORD).await.is_ok());
}

#[tokio::test]
async fn signing_up_signs_in_and_a_taken_email_does_not() {
    let (server, store) = (server().await, Arc::new(Memory::default()));
    let new = json!({ "email": EMAIL, "display_name": "Uxía", "password": PASSWORD });
    on("POST /accounts")
        .and(body_json(new))
        .respond_with(answer(201, someone()))
        .mount(&server)
        .await;
    on("POST /accounts")
        .respond_with(error(409, "email_taken"))
        .with_priority(9)
        .mount(&server)
        .await;
    let backend = app(&server, &store);
    let taken = backend.sign_up("other@example.org", "Uxía", PASSWORD).await;
    assert_eq!((taken, store.now()), (Err(Failure::Refused(Refusal::EmailTaken)), None));
    assert_eq!(
        backend.sign_up(EMAIL, "Uxía", PASSWORD).await.unwrap().display_name,
        "Uxía"
    );
    assert!(store.now().is_some());
}

#[tokio::test]
async fn signing_up_again_after_half_of_it_worked_signs_in() {
    let (server, store) = (server().await, Arc::new(Memory::default()));
    let taken = on("POST /accounts").respond_with(error(409, "email_taken"));
    taken.mount(&server).await;
    let backend = app(&server, &store);
    assert!(backend.sign_up(EMAIL, "Uxía", PASSWORD).await.is_ok());
    assert_eq!(store.now().as_deref(), Some("t0ken"));
}

#[tokio::test]
async fn an_answer_cut_short_keeps_no_token() {
    let (server, store) = (MockServer::start().await, Arc::new(Memory::default()));
    let cut = on("POST /sessions").respond_with(answer(201, json!({ "token": "t0ken" })));
    cut.mount(&server).await;
    let signed_in = app(&server, &store).sign_in(EMAIL, PASSWORD).await;
    assert_eq!((signed_in, store.now()), (Err(Failure::Unreachable), None));
}

#[tokio::test]
async fn signing_out_forgets_the_token_unless_the_server_was_not_told() {
    for route in ["/sessions/current", "/sessions"] {
        let (server, store) = (server().await, Memory::with("t0ken"));
        let backend = app(&server, &store);
        backend.resume().await.unwrap();
        let leave = || async {
            if route == "/sessions" {
                backend.sign_out_everywhere().await
            } else {
                backend.sign_out().await
            }
        };
        assert_eq!(leave().await, Err(Failure::Unreachable), "nothing answers yet");
        assert!(store.now().is_some());
        let told = on(&format!("DELETE {route}")).and(header("Authorization", "Bearer t0ken"));
        told.respond_with(ResponseTemplate::new(204))
            .expect(1)
            .with_priority(1)
            .mount(&server)
            .await;
        assert_eq!((leave().await, store.now()), (Ok(()), None));
    }
}

#[tokio::test]
async fn the_web_asks_for_a_cookie_and_never_sees_a_token() {
    let server = MockServer::start().await;
    let sign_in = on("POST /sessions").and(body_partial_json(json!({ "keep": "cookie" })));
    sign_in
        .respond_with(answer(201, signed_in(None)))
        .expect(1)
        .mount(&server)
        .await;
    on("GET /me")
        .respond_with(answer(200, someone()))
        .expect(1)
        .mount(&server)
        .await;
    let web = Backend::at(server.uri(), SHORT, None);
    assert_eq!(web.sign_in(EMAIL, PASSWORD).await.unwrap().id, 1);
    assert_eq!(web.resume().await.unwrap().unwrap().id, 1);
    let asked = server.received_requests().await.unwrap();
    assert!(
        asked
            .iter()
            .all(|request| !request.headers.contains_key("authorization"))
    );
}

#[tokio::test]
async fn admins_find_accounts_and_change_their_type() {
    let (server, store) = (MockServer::start().await, Arc::new(Memory::default()));
    let find = on("GET /admin/accounts").and(query_param("email", "a+b@example.org"));
    let whole = contract(include_str!("../../../../../contract/account-for-admin.json"));
    find.respond_with(answer(200, whole.clone())).mount(&server).await;
    on("GET /admin/accounts")
        .respond_with(error(404, "not_found"))
        .with_priority(9)
        .mount(&server)
        .await;
    let mut changed = whole;
    changed["kind"] = json!("priority");
    let change = on("PATCH /admin/accounts/1").and(body_json(json!({ "kind": "priority" })));
    change.respond_with(answer(200, changed)).mount(&server).await;
    let backend = app(&server, &store);
    assert_eq!(backend.find_account("nobody@example.org").await, Ok(None));
    let found = backend.find_account("a+b@example.org").await.unwrap().unwrap();
    assert_eq!(found.kind, AccountKind::Standard);
    let account = backend.set_kind(found.account.id, found.kind.other()).await.unwrap();
    assert_eq!(
        (account.kind, account.kind.other()),
        (AccountKind::Priority, AccountKind::Standard)
    );
}
