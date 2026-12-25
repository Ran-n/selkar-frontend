/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:36.480799
+ Revised: 	2026/12/25 17:58:48.823215
*/

//! Preorders and sign-ups as the server tells them, and what is written in a preorder's form.

mod form;
mod status;

pub use form::{CURRENCIES, Form, Term, Terms};
pub use status::{PreorderStatus, ReservationStatus};

use jiff::Timestamp;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};

/// Something else the server names: by its number, or whole when it was asked for.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum Link<T> {
    /// Its number.
    Id(i64),
    /// All of it.
    Whole(Box<T>),
}

impl<T> Link<T> {
    /// The thing, if the server sent it whole.
    #[must_use]
    pub fn whole(&self) -> Option<&T> {
        match self {
            Self::Id(_) => None,
            Self::Whole(whole) => Some(whole),
        }
    }
}

/// A shop, as buyers see it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Shop {
    /// Its number.
    pub id: i64,
    /// Its name.
    pub name: String,
}

/// How a vendor shares out the units. The server works out who gets how many.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sharing {
    /// As many as each person gets at first; `None` is as many as they asked for.
    pub limit: Option<i32>,
}

impl Sharing {
    /// The highest limit.
    pub const MOST: i32 = 1_000_000;

    /// The limit written in `text`, if it can be one.
    #[must_use]
    pub fn limited(text: &str) -> Option<Self> {
        let limit = text
            .trim()
            .parse()
            .ok()
            .filter(|limit| (1..=Self::MOST).contains(limit));
        limit.map(|limit| Self { limit: Some(limit) })
    }
}

/// A preorder.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Preorder {
    /// Its number.
    pub id: i64,
    /// Whose it is.
    pub vendor: Link<Shop>,
    /// What it is.
    pub title: String,
    /// More about it.
    pub description: String,
    /// One unit's price in the currency's smallest unit.
    pub unit_price_cents: Option<i64>,
    /// The price's currency.
    pub currency: Option<String>,
    /// How many units there are; `None` is as many as are asked for.
    pub total_quantity: Option<i32>,
    /// The most one buyer can ask for.
    pub max_per_buyer: i32,
    /// When sign-ups end.
    pub closes_at: Timestamp,
    /// When the units should arrive.
    pub expected_on: Option<Date>,
    /// Where it stands.
    pub status: PreorderStatus,
    /// The units asked for.
    pub requested_quantity: i64,
    /// The units given.
    pub granted_quantity: i64,
    /// Whether whoever asked could sign up now.
    #[serde(default)]
    pub can_sign_up: bool,
    /// How its units are shared out, once they are; only its vendor is told.
    pub sharing: Option<Sharing>,
    /// Where its vendor can move it; only its vendor is told.
    pub next_statuses: Option<Vec<PreorderStatus>>,
}

impl Preorder {
    /// Whether it is of the account that asked.
    #[must_use]
    pub fn is_own(&self) -> bool {
        self.next_statuses.is_some()
    }
}

/// One past change of status.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct StatusChange {
    /// What it became.
    pub status: PreorderStatus,
    /// What the vendor said.
    pub note: Option<String>,
    /// When.
    pub changed_at: Timestamp,
}

/// One buyer's sign-up for one preorder. Its vendor isn't told when it was made.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Reservation {
    /// Its number.
    pub id: i64,
    /// For what.
    pub preorder: Link<Preorder>,
    /// Whose, by the name others see; only the vendor is told.
    pub buyer_name: Option<String>,
    /// The units asked for.
    pub requested_quantity: i32,
    /// The units given; `None` until the vendor decides.
    pub granted_quantity: Option<i32>,
    /// Where it stands.
    pub status: ReservationStatus,
    /// What the vendor said when cancelling it.
    pub note: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_a_limit_is_a_number_of_units() {
        assert_eq!(Sharing::limited(" 2 "), Some(Sharing { limit: Some(2) }));
        for text in ["", "0", "-1", "1,5", "dous", "1000001"] {
            assert_eq!(Sharing::limited(text), None, "{text}");
        }
    }
}
