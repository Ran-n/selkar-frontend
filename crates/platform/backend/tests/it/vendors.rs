/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 14:19:15.142429
+ Revised: 	2026/12/24 14:19:15.142429
*/

//! Shops: applying, editing and deciding.

use std::sync::Arc;

use selkar_accounts::{Failure, Refusal, VendorStatus};
use serde_json::json;
use wiremock::MockServer;
use wiremock::matchers::{body_json, query_param};

use crate::support::{Memory, answer, app, error, on, shop};

#[tokio::test]
async fn an_account_without_a_shop_applies_and_edits() {
    let (server, store) = (MockServer::start().await, Arc::new(Memory::default()));
    let written = json!({ "name": "A Tenda", "description": "Cartas" });
    on("GET /me/vendor")
        .respond_with(error(404, "not_found"))
        .mount(&server)
        .await;
    on("POST /vendors")
        .and(body_json(&written))
        .respond_with(answer(201, shop("pending")))
        .mount(&server)
        .await;
    on("PATCH /vendors/1")
        .and(body_json(&written))
        .respond_with(error(409, "name_taken"))
        .mount(&server)
        .await;
    let backend = app(&server, &store);
    assert_eq!(backend.my_vendor().await, Ok(None));
    let vendor = backend.save_vendor(None, "A Tenda", "Cartas").await.unwrap();
    assert_eq!((vendor.id, vendor.status), (1, VendorStatus::Pending));
    let edited = backend.save_vendor(Some(1), "A Tenda", "Cartas").await;
    assert_eq!(edited, Err(Failure::Refused(Refusal::NameTaken)));
}

#[tokio::test]
async fn admins_see_who_waits_and_decide() {
    let (server, store) = (MockServer::start().await, Arc::new(Memory::default()));
    let list = on("GET /admin/vendors").and(query_param("status", "pending"));
    list.respond_with(answer(200, json!({ "data": [shop("pending")] })))
        .mount(&server)
        .await;
    let decision = on("POST /admin/vendors/1/status").and(body_json(json!({ "status": "approved", "note": "Ola" })));
    decision
        .respond_with(answer(200, shop("approved")))
        .mount(&server)
        .await;
    let backend = app(&server, &store);
    assert_eq!(backend.waiting_vendors().await.unwrap().len(), 1);
    let decided = backend.decide(1, VendorStatus::Approved, "Ola").await.unwrap();
    assert_eq!(decided.status, VendorStatus::Approved);
}
