/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 14:19:14.873654
+ Revised: 	2026/12/25 17:58:48.971061
*/

//! Signing up, in and out, and what admins do with accounts.

use reqwest::Method;
use selkar_accounts::{Account, AccountKind, Failure, Refusal, WholeAccount};
use serde::Deserialize;
use serde_json::json;

use crate::{Backend, found};

#[derive(Deserialize)]
struct SignedIn {
    account: Account,
    /// Not on the web, where the cookie has it.
    token: Option<String>,
}

impl Backend {
    /// The account that was signed in at the last run, if it still is.
    pub async fn resume(&self) -> Result<Option<Account>, Failure> {
        self.keep.load().await;
        if self.keep.token().is_none() && !self.keep.in_cookie() {
            return Ok(None);
        }
        let me = self.answer(self.request(Method::GET, "me")).await;
        match me {
            Err(Failure::SignedOut) => Ok(None),
            answer => answer.map(Some),
        }
    }

    /// Makes an account and signs in to it. When the account was made but its answer got lost, or signing in failed, a
    /// second try finds the email taken; the same password then shows it is the same person.
    pub async fn sign_up(&self, email: &str, display_name: &str, password: &str) -> Result<Account, Failure> {
        let body = json!({ "email": email, "display_name": display_name, "password": password });
        let taken = Failure::Refused(Refusal::EmailTaken);
        match self.send(self.request(Method::POST, "accounts").json(&body)).await {
            Ok(_) => self.sign_in(email, password).await,
            Err(failure) if failure == taken => {
                let wrong = Failure::Refused(Refusal::WrongCredentials);
                let signed_in = self.sign_in(email, password).await;
                signed_in.map_err(|failure| if failure == wrong { taken } else { failure })
            }
            Err(failure) => Err(failure),
        }
    }

    /// Signs in and keeps the sign-in for the next run.
    pub async fn sign_in(&self, email: &str, password: &str) -> Result<Account, Failure> {
        let keep = if self.keep.in_cookie() { "cookie" } else { "token" };
        let body = json!({ "email": email, "password": password, "keep": keep });
        let request = self.request(Method::POST, "sessions").json(&body);
        let SignedIn { account, token } = self.answer(request).await?;
        if let Some(token) = token {
            self.keep.save(token).await;
        }
        Ok(account)
    }

    /// Ends this sign-in.
    pub async fn sign_out(&self) -> Result<(), Failure> {
        self.end("sessions/current").await
    }

    /// Ends every sign-in of the account, on every device.
    pub async fn sign_out_everywhere(&self) -> Result<(), Failure> {
        self.end("sessions").await
    }

    async fn end(&self, path: &str) -> Result<(), Failure> {
        match self.send(self.request(Method::DELETE, path)).await {
            Ok(_) | Err(Failure::SignedOut) => {
                self.keep.forget().await;
                Ok(())
            }
            Err(failure) => Err(failure),
        }
    }

    /// For admins: the account with exactly that email.
    pub async fn find_account(&self, email: &str) -> Result<Option<WholeAccount>, Failure> {
        found(
            self.answer(self.request(Method::GET, "admin/accounts").query(&[("email", email)]))
                .await,
        )
    }

    /// For admins: changes an account's type.
    pub async fn set_kind(&self, account: i64, kind: AccountKind) -> Result<WholeAccount, Failure> {
        let request = self.request(Method::PATCH, &format!("admin/accounts/{account}"));
        self.answer(request.json(&json!({ "kind": kind }))).await
    }
}
