/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:08:13.047469
+ Revised: 	2026/12/25 16:08:13.047469
*/

//! Whether the server can be reached.

use selkar_backend_client::Backend;
use selkar_connection::Connection;
use serde_json::json;
use wiremock::{MockServer, ResponseTemplate};

use crate::support::{SHORT, answer, on};

async fn connection_when(reply: ResponseTemplate) -> Connection {
    let server = MockServer::start().await;
    on("GET /health").respond_with(reply).expect(1).mount(&server).await;
    Backend::at(format!("{}/", server.uri()), SHORT, None)
        .connection()
        .await
}

#[tokio::test]
async fn a_working_server_is_connected() {
    // the backend's contract/health.json
    assert_eq!(
        connection_when(answer(200, json!({ "status": "ok" }))).await,
        Connection::Connected
    );
}

#[tokio::test]
async fn an_error_a_wrong_status_and_a_strange_page_are_unreachable() {
    let answers = [
        ResponseTemplate::new(500),
        answer(200, json!({ "status": "down" })),
        ResponseTemplate::new(200).set_body_string("<html>Sign in to this Wi-Fi</html>"),
    ];
    for reply in answers {
        assert_eq!(connection_when(reply).await, Connection::Unreachable);
    }
}

#[tokio::test]
async fn a_slow_server_and_none_at_all_are_unreachable() {
    let slow = answer(200, json!({ "status": "ok" })).set_delay(SHORT * 10);
    assert_eq!(connection_when(slow).await, Connection::Unreachable);
    let nobody = Backend::at("http://127.0.0.1:1", SHORT, None);
    assert_eq!(nobody.connection().await, Connection::Unreachable);
}
