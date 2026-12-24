/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:08.697884
+ Revised: 	2026/12/24 12:22:08.697884
*/

//! Selkar's server over HTTP. Every request ends within [`TIMEOUT`].

use std::time::Duration;

use selkar_connection::{Connection, Health};

/// The longest a request may take.
pub const TIMEOUT: Duration = Duration::from_secs(10);

#[cfg(not(target_arch = "wasm32"))]
const LOCAL_SERVER: &str = "http://127.0.0.1:8000";

/// A client for one server; clones share its connections.
#[derive(Clone, Debug)]
pub struct Backend {
    http: reqwest::Client,
    base: String,
    timeout: Duration,
}

impl Backend {
    /// The server this build talks to.
    #[must_use]
    pub fn for_this_build() -> Self {
        Self::at(server_address(), TIMEOUT)
    }

    /// The server at `base`, such as `http://127.0.0.1:8000`.
    #[must_use]
    pub fn at(base: impl Into<String>, timeout: Duration) -> Self {
        let base = base.into().trim_end_matches('/').to_owned();
        Self {
            http: reqwest::Client::new(),
            base,
            timeout,
        }
    }

    /// Asks the server whether it works.
    pub async fn connection(&self) -> Connection {
        match self.health().await {
            Ok(health) => health.into(),
            Err(error) => {
                tracing::warn!(target: "selkar::backend", %error, "the server can't be reached");
                Connection::Unreachable
            }
        }
    }

    async fn health(&self) -> Result<Health, reqwest::Error> {
        let request = self
            .http
            .get(format!("{}/api/v1/health", self.base))
            .timeout(self.timeout);
        request.send().await?.error_for_status()?.json().await
    }
}

/// `SELKAR_API_URL` as it was when the app was built, else the server on this computer.
#[cfg(not(target_arch = "wasm32"))]
fn server_address() -> String {
    option_env!("SELKAR_API_URL").unwrap_or(LOCAL_SERVER).to_owned()
}

/// The page's own origin: the site passes `/api` on to the server, so the sign-in cookie can be
/// `SameSite=Strict` and no cross-origin rule is needed.
#[cfg(target_arch = "wasm32")]
fn server_address() -> String {
    let origin = web_sys::window().and_then(|window| window.location().origin().ok());
    origin.unwrap_or_else(|| {
        tracing::error!(target: "selkar::backend", "the page has no origin");
        String::new()
    })
}
