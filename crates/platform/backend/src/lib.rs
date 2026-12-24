/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:33.285346
+ Revised: 	2026/12/24 16:05:13.758188
*/

//! Selkar's server over HTTP. Every request ends within [`TIMEOUT`]. It also keeps the sign-in: apps send a token from
//! the system's store, and the web has a cookie the browser sends by itself.

mod accounts;
mod address;
mod keep;
mod notifications;
mod preorders;
mod reservations;
mod vendors;

pub use preorders::Wanted;
pub use reservations::Settle;

use std::sync::Arc;
use std::time::Duration;

use reqwest::{Method, RequestBuilder, Response, StatusCode};
use selkar_accounts::{Failure, Refusal, TokenStore};
use selkar_connection::{Connection, Health};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::keep::Keep;

/// The longest a request may take.
pub const TIMEOUT: Duration = Duration::from_secs(10);

const LOG: &str = "selkar::backend";

/// A client for one server; clones share its connections and its sign-in.
#[derive(Clone)]
pub struct Backend {
    http: reqwest::Client,
    base: String,
    timeout: Duration,
    keep: Keep,
}

/// The most entries the server answers at once.
const PAGE: usize = 100;

#[derive(Deserialize)]
struct List<T> {
    data: Vec<T>,
}

#[derive(Deserialize)]
struct ErrorBody {
    error: ErrorCode,
}

#[derive(Deserialize)]
struct ErrorCode {
    code: String,
}

impl Backend {
    /// The server this build talks to, with the token in `store`; none on the web.
    #[must_use]
    pub fn for_this_build(store: Option<Arc<dyn TokenStore>>) -> Self {
        Self::at(address::of_this_build(), TIMEOUT, store)
    }

    /// The server at `base`, such as `http://127.0.0.1:8000`.
    #[must_use]
    pub fn at(base: impl Into<String>, timeout: Duration, store: Option<Arc<dyn TokenStore>>) -> Self {
        let base = base.into().trim_end_matches('/').to_owned();
        Self {
            http: reqwest::Client::new(),
            base,
            timeout,
            keep: Keep::new(store),
        }
    }

    /// Asks the server whether it works.
    pub async fn connection(&self) -> Connection {
        let health = self.answer::<Health>(self.request(Method::GET, "health")).await;
        health.map_or(Connection::Unreachable, Into::into)
    }

    fn request(&self, method: Method, path: &str) -> RequestBuilder {
        let request = self
            .http
            .request(method, format!("{}/api/v1/{path}", self.base))
            .timeout(self.timeout);
        match self.keep.token() {
            Some(token) => request.bearer_auth(token),
            None => request,
        }
    }

    /// Sends the request and reads what it answers.
    async fn answer<T: DeserializeOwned>(&self, request: RequestBuilder) -> Result<T, Failure> {
        self.send(request).await?.json().await.map_err(unreachable)
    }

    /// The first `count` entries of a list, in as many requests as it takes. Each one needs the number of the last entry
    /// before it, so they can't be sent together.
    async fn pages<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, String)],
        (count, id): (usize, fn(&T) -> i64),
    ) -> Result<Vec<T>, Failure> {
        let mut entries: Vec<T> = Vec::new();
        loop {
            let limit = (count - entries.len()).min(PAGE);
            let after = entries.last().map_or(0, id);
            let page = [("limit", limit.to_string()), ("after", after.to_string())];
            let request = self.request(Method::GET, path).query(query).query(&page);
            let List { data } = self.answer(request).await?;
            let is_last = data.len() < limit;
            entries.extend(data);
            if is_last || entries.len() >= count {
                return Ok(entries);
            }
        }
    }

    /// Sends the request; an error answer becomes a [`Failure`], and an ended sign-in is forgotten.
    async fn send(&self, request: RequestBuilder) -> Result<Response, Failure> {
        let response = request.send().await.map_err(unreachable)?;
        let status = response.status();
        if status.is_success() {
            return Ok(response);
        }
        let Ok(ErrorBody { error }) = response.json().await else {
            tracing::warn!(target: LOG, %status, "an answer that isn't Selkar's");
            return Err(Failure::Unreachable);
        };
        tracing::info!(target: LOG, %status, code = error.code, "the server refused");
        match (status, error.code.as_str()) {
            (StatusCode::UNAUTHORIZED, "signed_out") => {
                self.keep.forget().await;
                Err(Failure::SignedOut)
            }
            (StatusCode::SERVICE_UNAVAILABLE, _) => Err(Failure::Unreachable),
            (_, code) => Err(Failure::Refused(Refusal::from_code(code))),
        }
    }
}

fn unreachable(error: reqwest::Error) -> Failure {
    // without the address, which can hold an email
    tracing::warn!(target: LOG, error = %error.without_url(), "the server can't be reached");
    Failure::Unreachable
}

/// `None` for something that isn't there.
fn found<T>(answer: Result<T, Failure>) -> Result<Option<T>, Failure> {
    match answer {
        Err(Failure::Refused(Refusal::NotFound)) => Ok(None),
        answer => answer.map(Some),
    }
}
