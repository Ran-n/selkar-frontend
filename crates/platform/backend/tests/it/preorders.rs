/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:36.741201
+ Revised: 	2026/12/25 17:58:49.641282
*/

//! Preorders and sign-ups, against the server's exact answers.

use jiff::tz::TimeZone;
use selkar_accounts::{Failure, Refusal};
use selkar_backend_client::{Settle, Wanted};
use selkar_preorders::{Form, PreorderStatus, ReservationStatus, Sharing};
use serde_json::{Value, json};
use wiremock::matchers::{body_json, query_param};

use crate::support::{answer, contract, error, mount, on, start};

fn own() -> Value {
    contract(include_str!("../../../../../contract/preorder-own.json"))
}

fn reservation() -> Value {
    contract(include_str!("../../../../../contract/reservation.json"))
}

#[tokio::test]
async fn preorders_are_listed_by_what_is_wanted() {
    let (server, backend) = start().await;
    let list = contract(include_str!("../../../../../contract/preorders-expanded.json"));
    let asked = on("GET /preorders")
        .and(query_param("status", "open,closed"))
        .and(query_param("vendor", "1"))
        .and(query_param("search", "caixa"))
        .and(query_param("can_sign_up", "true"))
        .and(query_param("expand", "vendor"));
    mount(&server, asked, answer(200, list)).await;
    let wanted = Wanted {
        statuses: vec![PreorderStatus::Open, PreorderStatus::Closed],
        can_sign_up: true,
        vendor: Some(1),
        search: " caixa ".into(),
    };
    let found = backend.preorders(&wanted, 20).await.unwrap();
    assert_eq!(found[0].vendor.whole().unwrap().name, "A Tenda");
    assert!(!found[0].is_own());
}

#[tokio::test]
async fn long_lists_come_in_pages() {
    let (server, backend) = start().await;
    let entry = |id: i64| {
        let mut entry = reservation();
        entry["id"] = json!(id);
        entry
    };
    let first: Vec<_> = (1..=100).map(entry).collect();
    let page = |after: &str| on("GET /preorders/1/reservations").and(query_param("after", after));
    mount(&server, page("0"), answer(200, json!({ "data": first }))).await;
    mount(&server, page("100"), answer(200, json!({ "data": [entry(101)] }))).await;
    assert_eq!(backend.reservations(1).await.unwrap().len(), 101);
}

#[tokio::test]
async fn a_vendor_writes_moves_and_follows_a_preorder() {
    let (server, backend) = start().await;
    let form = Form {
        title: "Caixa".into(),
        ..Form::new(jiff::Timestamp::UNIX_EPOCH, &TimeZone::UTC)
    };
    let terms = form.terms(PreorderStatus::Draft, &TimeZone::UTC).unwrap();
    mount(
        &server,
        on("POST /preorders").and(body_json(&terms)),
        answer(201, own()),
    )
    .await;
    let made = backend.save_preorder(None, &terms).await.unwrap();
    assert!(made.is_own() && made.next_statuses.unwrap().contains(&PreorderStatus::Closed));
    mount(&server, on("PATCH /preorders/1"), error(409, "not_editable")).await;
    let edited = backend.save_preorder(Some(1), &terms).await;
    assert_eq!(edited, Err(Failure::Refused(Refusal::NotEditable)));
    let step = on("POST /preorders/1/status").and(body_json(json!({ "status": "ordered", "note": "" })));
    mount(&server, step, error(409, "undecided")).await;
    let moved = backend.move_preorder(1, PreorderStatus::Ordered, "").await;
    assert_eq!(moved, Err(Failure::Refused(Refusal::Undecided)));
    mount(&server, on("GET /preorders/1"), answer(200, own())).await;
    assert_eq!(backend.preorder(1).await.unwrap().title, "Caixa");
    let history = contract(include_str!("../../../../../contract/preorder-history.json"));
    mount(&server, on("GET /preorders/1/history"), answer(200, history)).await;
    assert_eq!(
        backend.preorder_history(1).await.unwrap()[0].status,
        PreorderStatus::Open
    );
}

#[tokio::test]
async fn a_buyer_signs_up_changes_and_leaves() {
    let (server, backend) = start().await;
    mount(&server, on("GET /preorders/1/reservation"), error(404, "not_found")).await;
    assert_eq!(backend.my_reservation(1).await, Ok(None));
    let wish = on("PUT /preorders/1/reservation").and(body_json(json!({ "quantity": 4 })));
    mount(&server, wish, answer(200, reservation())).await;
    let placed = backend.reserve(1, 4).await.unwrap();
    assert_eq!(
        (placed.status, placed.requested_quantity),
        (ReservationStatus::Requested, 4)
    );
    mount(
        &server,
        on("DELETE /preorders/1/reservation"),
        answer(200, reservation()),
    )
    .await;
    assert!(backend.cancel_sign_up(1).await.is_ok());
    mount(
        &server,
        on("POST /preorders/1/reservation/decline"),
        error(409, "wrong_preorder_status"),
    )
    .await;
    assert_eq!(backend.decline(1).await, Err(Failure::Refused(Refusal::Changed)));
    let mine = contract(include_str!("../../../../../contract/reservations-with-preorder.json"));
    mount(&server, on("GET /me/reservations"), answer(200, mine)).await;
    let mine = backend.my_reservations(20).await.unwrap();
    assert_eq!(mine[0].preorder.whole().unwrap().status, PreorderStatus::Open);
}

#[tokio::test]
async fn a_vendor_shares_out_and_settles_many_at_once() {
    let (server, backend) = start().await;
    let theirs = contract(include_str!("../../../../../contract/reservations-for-vendor.json"));
    mount(&server, on("GET /preorders/1/reservations"), answer(200, theirs)).await;
    let held = backend.reservations(1).await.unwrap();
    assert_eq!(held[0].buyer_name.as_deref(), Some("Uxía"));
    for (limit, reply) in [
        (Some(2), answer(200, json!(null))),
        (None, error(409, "wrong_preorder_status")),
    ] {
        let asked = on("PUT /preorders/1/sharing").and(body_json(json!({ "limit": limit })));
        mount(&server, asked, reply).await;
    }
    assert_eq!(backend.share_out(1, Sharing { limit: Some(2) }).await, Ok(()));
    assert_eq!(
        backend.share_out(1, Sharing { limit: None }).await,
        Err(Failure::Refused(Refusal::Changed))
    );
    for (how, status) in [
        (Settle::Collected, "collected"),
        (Settle::Cancelled, "cancelled_by_vendor"),
    ] {
        let body = json!({ "reservations": [1, 2], "status": status, "note": "Ola" });
        let asked = on("POST /preorders/1/reservations/bulk-status").and(body_json(body));
        mount(&server, asked, answer(200, json!({ "data": [] }))).await;
        assert_eq!(backend.settle(1, (how, "Ola"), &[1, 2]).await, Ok(()));
    }
}
