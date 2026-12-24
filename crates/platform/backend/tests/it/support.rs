/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 14:19:15.064331
+ Revised: 	2026/12/24 16:05:14.005684
*/

//! A stand-in server, and a token store in memory.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use selkar_accounts::{StoreFailure, TokenStore};
use selkar_backend_client::Backend;
use serde_json::{Value, json};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockBuilder, MockServer, ResponseTemplate};

pub const SHORT: Duration = Duration::from_millis(300);

/// Stands in for every system's store.
#[derive(Default)]
pub struct Memory {
    pub token: Mutex<Option<String>>,
    pub is_broken: bool,
}

impl Memory {
    pub fn with(token: &str) -> Arc<Self> {
        Arc::new(Self {
            token: Mutex::new(Some(token.into())),
            is_broken: false,
        })
    }

    pub fn now(&self) -> Option<String> {
        self.token.lock().unwrap().clone()
    }

    fn work(&self) -> Result<(), StoreFailure> {
        if self.is_broken {
            Err(StoreFailure("no store here".into()))
        } else {
            Ok(())
        }
    }
}

impl TokenStore for Memory {
    fn read(&self) -> Result<Option<String>, StoreFailure> {
        self.work().map(|()| self.now())
    }

    fn write(&self, token: &str) -> Result<(), StoreFailure> {
        self.work().map(|()| *self.token.lock().unwrap() = Some(token.into()))
    }

    fn forget(&self) -> Result<(), StoreFailure> {
        self.work().map(|()| *self.token.lock().unwrap() = None)
    }
}

/// An app that keeps its token in `store`.
pub fn app(server: &MockServer, store: &Arc<Memory>) -> Backend {
    let store: Arc<dyn TokenStore> = store.clone();
    Backend::at(server.uri(), SHORT, Some(store))
}

/// A request to `"METHOD /path"` under `/api/v1`.
pub fn on(route: &str) -> MockBuilder {
    let (verb, rest) = route.split_once(' ').unwrap();
    Mock::given(method(verb)).and(path(format!("/api/v1{rest}")))
}

pub fn answer(status: u16, body: Value) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_json(body)
}

pub fn error(status: u16, code: &str) -> ResponseTemplate {
    let mut body = contract(include_str!("../../../../../contract/error.json"));
    body["error"]["code"] = json!(code);
    answer(status, body)
}

/// One of the server's exact answers.
pub fn contract(file: &str) -> Value {
    serde_json::from_str(file).unwrap()
}

/// Account 1.
pub fn someone() -> Value {
    contract(include_str!("../../../../../contract/account.json"))
}

/// Account 1 signed in; without a token on the web.
pub fn signed_in(token: Option<&str>) -> Value {
    let mut body = contract(include_str!("../../../../../contract/session.json"));
    match token {
        Some(token) => body["token"] = json!(token),
        None => drop(body.as_object_mut().unwrap().remove("token")),
    }
    body
}

/// Shop 1, of account 1.
pub fn shop(status: &str) -> Value {
    let mut body = contract(include_str!("../../../../../contract/vendor.json"));
    body["status"] = json!(status);
    body
}

/// A server, and a client without a sign-in.
pub async fn start() -> (MockServer, Backend) {
    let server = MockServer::start().await;
    let backend = app(&server, &Arc::new(Memory::default()));
    (server, backend)
}

pub async fn mount(server: &MockServer, mock: MockBuilder, reply: ResponseTemplate) {
    mock.respond_with(reply).expect(1).mount(server).await;
}
