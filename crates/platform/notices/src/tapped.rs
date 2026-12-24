/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:46:33.020131
+ Revised: 	2026/12/24 16:05:17.048157
*/

//! What a pressed push was about.

use selkar_notifications::NotificationKind;
use serde_json::Value;

/// A push somebody pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tapped {
    /// Its entry in the list.
    pub notification: i64,
    /// What happened.
    pub kind: NotificationKind,
    /// To which preorder.
    pub preorder: Option<i64>,
}

impl Tapped {
    /// Reads the data the server put in the push, whose values are all texts.
    #[must_use]
    pub fn read(data: &str) -> Option<Self> {
        let data: Value = serde_json::from_str(data).ok()?;
        let number = |name: &str| data[name].as_str().and_then(|text| text.parse().ok());
        Some(Self {
            notification: number("notification")?,
            kind: NotificationKind::parse(data["kind"].as_str()?),
            preorder: number("preorder"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_the_data_of_a_push_is_read() {
        let full = Tapped::read(r#"{"notification": "5", "kind": "arrived", "preorder": "7", "title": "Caixa"}"#);
        let arrived = Tapped {
            notification: 5,
            kind: NotificationKind::Arrived,
            preorder: Some(7),
        };
        assert_eq!(full, Some(arrived));
        let shop = Tapped::read(r#"{"notification": "5", "kind": "shop_approved"}"#);
        assert_eq!(shop.map(|tapped| tapped.preorder), Some(None));
        for broken in ["", "{}", r#"{"notification": "x", "kind": "arrived"}"#] {
            assert_eq!(Tapped::read(broken), None);
        }
    }
}
