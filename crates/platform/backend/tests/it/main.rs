/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:09.130040
+ Revised: 	2026/12/24 12:22:09.130040
*/

//! The client against a stand-in server.
#![cfg(not(target_arch = "wasm32"))]

use std::time::Duration;

use selkar_backend_client::Backend;
use selkar_connection::Connection;
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const SHORT: Duration = Duration::from_millis(300);

async fn connection_when(answer: ResponseTemplate) -> Connection {
    let server = MockServer::start().await;
    let health = Mock::given(method("GET")).and(path("/api/v1/health"));
    health.respond_with(answer).expect(1).mount(&server).await;
    Backend::at(format!("{}/", server.uri()), SHORT).connection().await
}

#[tokio::test]
async fn a_working_server_is_connected() {
    let answer = ResponseTemplate::new(200).set_body_json(json!({ "status": "ok" }));
    assert_eq!(connection_when(answer).await, Connection::Connected);
}

#[tokio::test]
async fn an_error_a_wrong_status_and_a_strange_page_are_unreachable() {
    let answers = [
        ResponseTemplate::new(500),
        ResponseTemplate::new(200).set_body_json(json!({ "status": "down" })),
        ResponseTemplate::new(200).set_body_string("<html>Sign in to this Wi-Fi</html>"),
    ];
    for answer in answers {
        assert_eq!(connection_when(answer).await, Connection::Unreachable);
    }
}

#[tokio::test]
async fn a_slow_server_is_unreachable() {
    let answer = ResponseTemplate::new(200)
        .set_body_json(json!({ "status": "ok" }))
        .set_delay(SHORT * 10);
    assert_eq!(connection_when(answer).await, Connection::Unreachable);
}

#[tokio::test]
async fn no_server_is_unreachable() {
    let nobody = Backend::at("http://127.0.0.1:1", SHORT);
    assert_eq!(nobody.connection().await, Connection::Unreachable);
}
