/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:46:32.256371
+ Revised: 	2026/12/24 16:05:16.483603
*/

//! What the signed-in account is told, and its phone.

use reqwest::Method;
use selkar_accounts::Failure;
use selkar_notifications::{Notification, NotificationKind};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::Backend;

#[derive(Deserialize)]
struct Unread {
    count: i64,
}

#[derive(Serialize, Deserialize)]
struct OptOuts {
    kinds: Vec<NotificationKind>,
}

impl Backend {
    /// The newest `count` entries, with their preorders.
    pub async fn notifications(&self, count: usize) -> Result<Vec<Notification>, Failure> {
        let query = [("expand", "preorder".to_owned())];
        self.pages("me/notifications", &query, (count, |entry: &Notification| entry.id))
            .await
    }

    /// How many are unread.
    pub async fn unread(&self) -> Result<i64, Failure> {
        let request = self.request(Method::GET, "me/notifications/unread");
        self.answer::<Unread>(request).await.map(|unread| unread.count)
    }

    /// Marks one entry read.
    pub async fn mark_read(&self, id: i64) -> Result<(), Failure> {
        let request = self.request(Method::POST, "me/notifications/read");
        self.send(request.json(&json!({ "ids": [id] }))).await.map(|_| ())
    }

    /// Marks that entry and every older one read, so one that came meanwhile stays unread.
    pub async fn mark_read_through(&self, id: i64) -> Result<(), Failure> {
        let request = self.request(Method::POST, "me/notifications/read");
        self.send(request.json(&json!({ "through": id }))).await.map(|_| ())
    }

    /// Sends this sign-in's pushes to the phone with that token.
    pub async fn set_push_device(&self, token: &str) -> Result<(), Failure> {
        let request = self.request(Method::PUT, "me/push-device");
        self.send(request.json(&json!({ "token": token }))).await.map(|_| ())
    }

    /// The kinds that only go to the list.
    pub async fn push_opt_outs(&self) -> Result<Vec<NotificationKind>, Failure> {
        let request = self.request(Method::GET, "me/push-opt-outs");
        self.answer::<OptOuts>(request).await.map(|outs| outs.kinds)
    }

    /// Replaces them.
    pub async fn set_push_opt_outs(&self, kinds: Vec<NotificationKind>) -> Result<Vec<NotificationKind>, Failure> {
        let request = self.request(Method::PUT, "me/push-opt-outs");
        let answer = self.answer::<OptOuts>(request.json(&OptOuts { kinds })).await;
        answer.map(|outs| outs.kinds)
    }
}
