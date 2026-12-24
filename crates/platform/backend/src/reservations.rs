/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:36.680250
+ Revised: 	2026/12/24 15:15:36.680250
*/

//! Sign-ups: the buyer's own, and all of a preorder for its vendor.

use reqwest::Method;
use selkar_accounts::Failure;
use selkar_preorders::{Grant, Reservation};
use serde_json::{Value, json};

use crate::{Backend, found};

/// What a vendor does to sign-ups, many at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settle {
    /// The buyers have their units.
    Collected,
    /// They won't get them.
    Cancelled,
}

impl Backend {
    /// The signed-in account's live sign-up for the preorder.
    pub async fn my_reservation(&self, preorder: i64) -> Result<Option<Reservation>, Failure> {
        let request = self.request(Method::GET, &format!("preorders/{preorder}/reservation"));
        found(self.answer(request).await)
    }

    /// The account's newest `count` sign-ups, with their preorders.
    pub async fn my_reservations(&self, count: usize) -> Result<Vec<Reservation>, Failure> {
        let query = [("expand", "preorder,vendor".to_owned())];
        self.pages("me/reservations", &query, (count, |each: &Reservation| each.id))
            .await
    }

    /// Signs up for that many units, or changes how many.
    pub async fn reserve(&self, preorder: i64, quantity: i32) -> Result<Reservation, Failure> {
        let request = self.request(Method::PUT, &format!("preorders/{preorder}/reservation"));
        self.answer(request.json(&json!({ "quantity": quantity }))).await
    }

    /// Takes the sign-up back while sign-ups are open.
    pub async fn cancel_sign_up(&self, preorder: i64) -> Result<Reservation, Failure> {
        self.answer(self.request(Method::DELETE, &format!("preorders/{preorder}/reservation")))
            .await
    }

    /// Gives the granted units back.
    pub async fn decline(&self, preorder: i64) -> Result<Reservation, Failure> {
        let path = format!("preorders/{preorder}/reservation/decline");
        self.answer(self.request(Method::POST, &path)).await
    }

    /// For its vendor: everyone who signed up, in that order.
    pub async fn reservations(&self, preorder: i64) -> Result<Vec<Reservation>, Failure> {
        let query = [("expand", "buyer_account".to_owned())];
        let path = format!("preorders/{preorder}/reservations");
        self.pages(&path, &query, (usize::MAX, |each: &Reservation| each.id))
            .await
    }

    /// For its vendor: shares out units, all of it or nothing.
    pub async fn allocate(&self, preorder: i64, grants: &[Grant]) -> Result<(), Failure> {
        let request = self.request(Method::PUT, &format!("preorders/{preorder}/allocation"));
        self.send(request.json(&json!({ "grants": grants }))).await.map(|_| ())
    }

    /// For its vendor: marks sign-ups collected or cancels them, all of them or none.
    pub async fn settle(&self, preorder: i64, how: (Settle, &str), reservations: &[i64]) -> Result<(), Failure> {
        let status = match how.0 {
            Settle::Collected => "collected",
            Settle::Cancelled => "cancelled_by_vendor",
        };
        let body: Value = json!({ "reservations": reservations, "status": status, "note": how.1 });
        let request = self.request(Method::POST, &format!("preorders/{preorder}/reservations/bulk-status"));
        self.send(request.json(&body)).await.map(|_| ())
    }
}
