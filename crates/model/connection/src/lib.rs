/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:05.861166
+ Revised: 	2026/12/24 12:22:05.861166
*/

//! Whether the app can reach the server. The HTTP client finds out; the home screen shows it.

use serde::Deserialize;

/// What is known about the server right now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Connection {
    /// Asked, no answer yet.
    #[default]
    Checking,
    /// The server answered that it works.
    Connected,
    /// No answer in time, or an answer that isn't a working Selkar server.
    Unreachable,
}

/// The server's answer to a health question (`contract/health.json` in the backend).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Health {
    status: String,
}

impl From<Health> for Connection {
    fn from(health: Health) -> Self {
        if health.status == "ok" {
            Self::Connected
        } else {
            Self::Unreachable
        }
    }
}
