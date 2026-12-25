/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:36.625439
+ Revised: 	2026/12/25 17:58:49.199029
*/

//! Preorders: listing and reading for everyone, writing and moving for their vendor.

use reqwest::Method;
use selkar_accounts::Failure;
use selkar_preorders::{Preorder, PreorderStatus, StatusChange, Terms};
use serde_json::json;

use crate::{Backend, List};

/// Which preorders to list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wanted {
    /// Only those that stand at one of these; empty for all.
    pub statuses: Vec<PreorderStatus>,
    /// Only those the account can sign up for.
    pub can_sign_up: bool,
    /// Only this shop's.
    pub vendor: Option<i64>,
    /// Only those with this in their title or their shop's name.
    pub search: String,
}

impl Wanted {
    fn query(&self) -> Vec<(&'static str, String)> {
        let mut query = vec![("expand", "vendor".to_owned())];
        if !self.statuses.is_empty() {
            let names: Vec<_> = self.statuses.iter().map(|status| status.as_str()).collect();
            query.push(("status", names.join(",")));
        }
        if self.can_sign_up {
            query.push(("can_sign_up", "true".to_owned()));
        }
        query.extend(self.vendor.map(|vendor| ("vendor", vendor.to_string())));
        if !self.search.trim().is_empty() {
            query.push(("search", self.search.trim().to_owned()));
        }
        query
    }
}

impl Backend {
    /// The newest `count` preorders that match.
    pub async fn preorders(&self, wanted: &Wanted, count: usize) -> Result<Vec<Preorder>, Failure> {
        self.pages("preorders", &wanted.query(), (count, |preorder: &Preorder| preorder.id))
            .await
    }

    /// One preorder.
    pub async fn preorder(&self, id: i64) -> Result<Preorder, Failure> {
        let request = self.request(Method::GET, &format!("preorders/{id}"));
        self.answer(request.query(&[("expand", "vendor")])).await
    }

    /// Its changes of status, oldest first.
    pub async fn preorder_history(&self, id: i64) -> Result<Vec<StatusChange>, Failure> {
        let request = self.request(Method::GET, &format!("preorders/{id}/history"));
        self.answer::<List<StatusChange>>(request).await.map(|list| list.data)
    }

    /// Writes a draft, or changes the preorder numbered `id`.
    pub async fn save_preorder(&self, id: Option<i64>, terms: &Terms) -> Result<Preorder, Failure> {
        let request = match id {
            None => self.request(Method::POST, "preorders"),
            Some(id) => self.request(Method::PATCH, &format!("preorders/{id}")),
        };
        self.answer(request.json(terms)).await
    }

    /// Moves a preorder to another status.
    pub async fn move_preorder(&self, id: i64, status: PreorderStatus, note: &str) -> Result<Preorder, Failure> {
        let request = self.request(Method::POST, &format!("preorders/{id}/status"));
        self.answer(request.json(&json!({ "status": status, "note": note })))
            .await
    }
}
