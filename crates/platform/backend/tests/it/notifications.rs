/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:46:32.351457
+ Revised: 	2026/12/25 17:58:49.583685
*/

use selkar_notifications::NotificationKind;
use serde_json::json;
use wiremock::matchers::{body_json, query_param};

use crate::support::{answer, contract, mount, on, start};

#[tokio::test]
async fn the_list_comes_with_its_preorders_and_a_count() {
    let (server, backend) = start().await;
    let list = contract(include_str!("../../../../../contract/notifications.json"));
    let asked = on("GET /me/notifications").and(query_param("expand", "preorder"));
    mount(&server, asked, answer(200, list)).await;
    let unread = contract(include_str!("../../../../../contract/notifications-unread.json"));
    mount(&server, on("GET /me/notifications/unread"), answer(200, unread)).await;
    let found = backend.notifications(20).await.unwrap();
    let news: Vec<_> = found.iter().map(|entry| (entry.kind, entry.quantity)).collect();
    let expected = [
        (NotificationKind::ShareChanged, Some(2)),
        (NotificationKind::PreorderCancelled, None),
    ];
    assert_eq!(news, expected);
    let preorder = found[0].preorder.as_ref().and_then(|preorder| preorder.whole());
    assert_eq!(preorder.unwrap().title, "Caixa");
    assert_eq!(backend.unread().await, Ok(2));
}

#[tokio::test]
async fn entries_are_marked_one_by_one_or_up_to_one() {
    let (server, backend) = start().await;
    for body in [json!({ "ids": [3] }), json!({ "through": 9 })] {
        let asked = on("POST /me/notifications/read").and(body_json(body));
        mount(&server, asked, answer(204, json!(null))).await;
    }
    assert_eq!(backend.mark_read(3).await, Ok(()));
    assert_eq!(backend.mark_read_through(9).await, Ok(()));
}

#[tokio::test]
async fn a_phone_is_registered_and_kinds_are_turned_off() {
    let (server, backend) = start().await;
    let asked = on("PUT /me/push-device").and(body_json(json!({ "token": "phone" })));
    mount(&server, asked, answer(204, json!(null))).await;
    assert_eq!(backend.set_push_device("phone").await, Ok(()));
    let kinds = json!({ "kinds": ["ordered"] });
    mount(
        &server,
        on("GET /me/push-opt-outs"),
        answer(200, json!({ "kinds": [] })),
    )
    .await;
    let asked = on("PUT /me/push-opt-outs").and(body_json(&kinds));
    mount(&server, asked, answer(200, kinds.clone())).await;
    assert_eq!(backend.push_opt_outs().await, Ok(Vec::new()));
    let kept = backend.set_push_opt_outs(vec![NotificationKind::Ordered]).await;
    assert_eq!(kept, Ok(vec![NotificationKind::Ordered]));
}
