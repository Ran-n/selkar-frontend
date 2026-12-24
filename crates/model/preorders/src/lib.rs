/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:36.480799
+ Revised: 	2026/12/24 15:15:36.480799
*/

//! Preorders and sign-ups as the server tells them, what is written in a preorder's form, and ways to share out units.

mod form;
mod sharing;
mod status;

pub use form::{CURRENCIES, Form, Term, Terms};
pub use sharing::{Grant, Room, evenly, in_order, room};
pub use status::{PreorderStatus, ReservationStatus};

use jiff::Timestamp;
use jiff::civil::Date;
use serde::Deserialize;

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
    /// The units to get beyond the total; only its vendor is told.
    #[serde(default)]
    pub over_stock_quantity: i64,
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

/// A buyer, as the vendor sees them.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Buyer {
    /// The account's number.
    pub id: i64,
    /// The name others see.
    pub display_name: String,
}

/// One buyer's sign-up for one preorder.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Reservation {
    /// Its number.
    pub id: i64,
    /// For what.
    pub preorder: Link<Preorder>,
    /// Whose.
    pub buyer_account: Link<Buyer>,
    /// The units asked for.
    pub requested_quantity: i32,
    /// The units given; `None` until the vendor decides.
    pub granted_quantity: Option<i32>,
    /// Whether it always gets its units.
    pub had_priority: bool,
    /// Where it stands.
    pub status: ReservationStatus,
    /// What the vendor said when cancelling it.
    pub note: Option<String>,
    /// When the buyer signed up.
    pub created_at: Timestamp,
}
