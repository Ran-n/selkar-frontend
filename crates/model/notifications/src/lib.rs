/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:46:32.161871
+ Revised: 	2026/12/25 17:58:48.739865
*/

//! What people are told: the entries of their list, where each leads, and when to look for new ones.

mod kind;

pub use kind::{Leads, NotificationKind};

use std::time::Duration;

use jiff::Timestamp;
use selkar_preorders::{Link, Preorder};
use serde::Deserialize;

const SOONEST: Duration = Duration::from_secs(30);
const LATEST: Duration = Duration::from_secs(300);

/// One entry of the list.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Notification {
    /// Its number.
    pub id: i64,
    /// What happened.
    pub kind: NotificationKind,
    /// To which preorder.
    pub preorder: Option<Link<Preorder>>,
    /// The units you get now, when that is the news.
    pub quantity: Option<i32>,
    /// When.
    pub created_at: Timestamp,
    /// When it was read, if it was.
    pub read_at: Option<Timestamp>,
}

/// How long to wait before looking again, after `quiet` looks in a row that brought nothing new or failed. News comes in
/// bursts, as when a shop shares out its units and then orders them, so the wait is short after some and doubles from
/// there; the ceiling keeps the bell from being long out of date.
#[must_use]
pub fn next_look(quiet: u32) -> Duration {
    SOONEST.saturating_mul(2_u32.saturating_pow(quiet)).min(LATEST)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_looks_get_rarer_while_nothing_happens() {
        let seconds: Vec<_> = (0..6).map(|quiet| next_look(quiet).as_secs()).collect();
        assert_eq!(seconds, [30, 60, 120, 240, 300, 300]);
        assert_eq!(next_look(u32::MAX), LATEST);
    }

    #[test]
    fn unit_an_entry_reads_with_a_kind_of_a_newer_server() {
        let text =
            r#"{"id": 1, "kind": "brand_new", "preorder": 3, "created_at": "2027-01-01T00:00:00Z", "read_at": null}"#;
        let entry: Notification = serde_json::from_str(text).unwrap();
        assert_eq!(
            (entry.kind, entry.preorder),
            (NotificationKind::Other, Some(Link::Id(3)))
        );
    }
}
