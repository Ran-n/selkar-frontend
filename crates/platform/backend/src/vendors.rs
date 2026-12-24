/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:33.388675
+ Revised: 	2026/12/24 15:15:33.388675
*/

//! Shops: applying and editing for the owner, deciding for admins.

use reqwest::Method;
use selkar_accounts::{Failure, Vendor, VendorStatus};
use serde_json::json;

use crate::{Backend, List, found};

impl Backend {
    /// The signed-in account's shop.
    pub async fn my_vendor(&self) -> Result<Option<Vendor>, Failure> {
        found(self.answer(self.request(Method::GET, "me/vendor")).await)
    }

    /// Applies with a new shop, or edits the one numbered `id`.
    pub async fn save_vendor(&self, id: Option<i64>, name: &str, description: &str) -> Result<Vendor, Failure> {
        let request = match id {
            None => self.request(Method::POST, "vendors"),
            Some(id) => self.request(Method::PATCH, &format!("vendors/{id}")),
        };
        self.answer(request.json(&json!({ "name": name, "description": description })))
            .await
    }

    /// For admins: the shops waiting for a decision, oldest first, at most 100.
    pub async fn waiting_vendors(&self) -> Result<Vec<Vendor>, Failure> {
        let request = self
            .request(Method::GET, "admin/vendors")
            .query(&[("status", "pending"), ("limit", "100")]);
        self.answer::<List<Vendor>>(request).await.map(|list| list.data)
    }

    /// For admins: decides about a shop.
    pub async fn decide(&self, id: i64, status: VendorStatus, note: &str) -> Result<Vendor, Failure> {
        let request = self.request(Method::POST, &format!("admin/vendors/{id}/status"));
        self.answer(request.json(&json!({ "status": status, "note": note })))
            .await
    }
}
