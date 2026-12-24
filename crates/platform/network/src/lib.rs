/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:27.445558
+ Revised: 	2026/12/24 18:12:31.606721
*/

//! Network access: plain HTTPS requests with failures named in words a user can read.
//!
//! Knows nothing about releases; the updater uses it through [`HttpClient`].
//! It connects directly, without a proxy (`docs/design-decisions.md`, "The updater proves a file").

mod http;

pub use http::{HttpBody, HttpClient, HttpError, HttpOptions, UreqHttp};
