/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:36.217195
+ Revised: 	2026/12/24 15:36:24.753547
*/

//! The texts about preorders and sign-ups.

use selkar_preorders::{PreorderStatus, Reservation, ReservationStatus};

use crate::fill;

/// What buyers read, and what vendors read too. `{0}` and `{1}` are filled in with [`fill`](crate::fill).
#[derive(Debug, PartialEq, Eq)]
pub struct PreorderStrings {
    /// The way to the open preorders.
    pub preorders: &'static str,
    /// The way to your sign-ups.
    pub sign_ups: &'static str,
    /// Goes back to the list.
    pub back: &'static str,
    /// Shows more of a list.
    pub show_more: &'static str,
    /// Asks the server again.
    pub refresh: &'static str,
    /// The search field.
    pub search: &'static str,
    /// An empty list of open preorders.
    pub none_open: &'static str,
    /// The filter by shop.
    pub only_from: &'static str,
    /// Takes the filter away.
    pub remove_filter: &'static str,
    /// Whose it is.
    pub sold_by: &'static str,
    /// Units asked for, of a total.
    pub requested_of: &'static str,
    /// Units asked for, without a total.
    pub requested: &'static str,
    /// The deadline to come.
    pub closes: &'static str,
    /// The day the units should arrive.
    pub expected: &'static str,
    /// The most per buyer.
    pub at_most: &'static str,
    /// The price of one.
    pub price_each: &'static str,
    /// A status.
    pub draft: &'static str,
    /// A status.
    pub open: &'static str,
    /// A status.
    pub closed: &'static str,
    /// A status.
    pub ordered: &'static str,
    /// A status.
    pub arrived: &'static str,
    /// A status.
    pub fulfilled: &'static str,
    /// A status.
    pub cancelled: &'static str,
    /// The heading over the past statuses.
    pub history: &'static str,
    /// What signing up means.
    pub how_it_works: &'static str,
    /// The field for the units.
    pub how_many: &'static str,
    /// Takes one away.
    pub fewer: &'static str,
    /// Adds one.
    pub more: &'static str,
    /// Signs up.
    pub sign_me_up: &'static str,
    /// Changes the units asked for.
    pub change: &'static str,
    /// Leaves.
    pub cancel_sign_up: &'static str,
    /// Waiting for the vendor.
    pub you_asked: &'static str,
    /// Granted.
    pub you_got: &'static str,
    /// Refused.
    pub you_got_none: &'static str,
    /// Collected.
    pub you_have: &'static str,
    /// Gives the units back.
    pub decline: &'static str,
    /// Asked before giving them back.
    pub decline_sure: &'static str,
    /// Goes on.
    pub yes: &'static str,
    /// Leaves it as it is.
    pub no: &'static str,
    /// Signing up is over.
    pub too_late: &'static str,
    /// A priority account after closing.
    pub priority_late: &'static str,
    /// Your own preorder.
    pub own: &'static str,
    /// A sign-up's status.
    pub waiting: &'static str,
    /// A sign-up's status.
    pub granted: &'static str,
    /// A sign-up's status.
    pub refused: &'static str,
    /// Units you asked for.
    pub asked: &'static str,
    /// A sign-up's status.
    pub declined: &'static str,
    /// A sign-up's status.
    pub left: &'static str,
    /// A sign-up's status.
    pub cancelled_by_shop: &'static str,
    /// A sign-up's status.
    pub collected: &'static str,
    /// An empty list of your sign-ups.
    pub no_sign_ups: &'static str,
    /// The vendor's note.
    pub shop_says: &'static str,
}

/// What only vendors read. `{0}` and `{1}` are filled in with [`fill`](crate::fill).
#[derive(Debug, PartialEq, Eq)]
pub struct SellingStrings {
    /// The way to your shop.
    pub shop: &'static str,
    /// The heading over your preorders.
    pub your_preorders: &'static str,
    /// The filter by status.
    pub show: &'static str,
    /// No filter.
    pub all: &'static str,
    /// Starts a draft.
    pub new_preorder: &'static str,
    /// A field.
    pub title: &'static str,
    /// A field.
    pub description: &'static str,
    /// A field.
    pub price: &'static str,
    /// A field.
    pub currency: &'static str,
    /// A field.
    pub total: &'static str,
    /// What an empty total means.
    pub total_hint: &'static str,
    /// A field.
    pub max_per_buyer: &'static str,
    /// A field.
    pub deadline: &'static str,
    /// A field.
    pub expected_day: &'static str,
    /// Keeps the draft.
    pub create: &'static str,
    /// An empty list of yours.
    pub none_yours: &'static str,
    /// Units given.
    pub granted_units: &'static str,
    /// Priority went over the total.
    pub over_stock: &'static str,
    /// Beside a quantity that can't be granted.
    pub units_range: &'static str,
    /// A move.
    pub to_open: &'static str,
    /// A move.
    pub to_closed: &'static str,
    /// A move.
    pub to_ordered: &'static str,
    /// A move.
    pub to_arrived: &'static str,
    /// A move.
    pub to_fulfilled: &'static str,
    /// A move.
    pub to_cancelled: &'static str,
    /// Asked before the move.
    pub sure_fulfilled: &'static str,
    /// Asked before the move.
    pub sure_cancelled: &'static str,
    /// A field.
    pub buyers_note: &'static str,
    /// The heading over the allocation.
    pub share_out: &'static str,
    /// The room without a total.
    pub no_limit: &'static str,
    /// The room left.
    pub units_left: &'static str,
    /// Too many shared out.
    pub units_over: &'static str,
    /// A suggestion.
    pub first_come: &'static str,
    /// A suggestion.
    pub evenly: &'static str,
    /// Applies the allocation.
    pub confirm: &'static str,
    /// Beside a priority buyer.
    pub priority_mark: &'static str,
    /// Units a buyer asks for.
    pub asks_for: &'static str,
    /// The field for a buyer's units.
    pub units_for: &'static str,
    /// The heading over the sign-ups.
    pub buyers: &'static str,
    /// No sign-ups.
    pub nobody: &'static str,
    /// Picks every sign-up.
    pub all_of_them: &'static str,
    /// Many at once.
    pub mark_collected: &'static str,
    /// Many at once.
    pub cancel_some: &'static str,
    /// Asked before cancelling.
    pub cancel_some_sure: &'static str,
    /// When they signed up.
    pub signed_up_on: &'static str,
}

impl PreorderStrings {
    /// Where a preorder stands.
    #[must_use]
    pub fn status(&self, status: PreorderStatus) -> &'static str {
        match status {
            PreorderStatus::Draft => self.draft,
            PreorderStatus::Open => self.open,
            PreorderStatus::Closed => self.closed,
            PreorderStatus::Ordered => self.ordered,
            PreorderStatus::Arrived => self.arrived,
            PreorderStatus::Fulfilled => self.fulfilled,
            PreorderStatus::Cancelled => self.cancelled,
        }
    }

    /// Where a sign-up stands, with its units.
    #[must_use]
    pub fn standing(&self, reservation: &Reservation) -> String {
        let granted = reservation.granted_quantity.unwrap_or_default().to_string();
        let asked = reservation.requested_quantity.to_string();
        match reservation.status {
            ReservationStatus::Requested => self.waiting.into(),
            ReservationStatus::Granted => fill(self.granted, &[&granted, &asked]),
            ReservationStatus::Refused => self.refused.into(),
            ReservationStatus::DeclinedByBuyer => self.declined.into(),
            ReservationStatus::CancelledByBuyer => self.left.into(),
            ReservationStatus::CancelledByVendor => self.cancelled_by_shop.into(),
            ReservationStatus::Collected => fill(self.collected, &[&granted]),
        }
    }
}

impl SellingStrings {
    /// The button that moves a preorder there.
    #[must_use]
    pub fn step(&self, to: PreorderStatus) -> &'static str {
        match to {
            // nothing moves back to a draft
            PreorderStatus::Draft | PreorderStatus::Open => self.to_open,
            PreorderStatus::Closed => self.to_closed,
            PreorderStatus::Ordered => self.to_ordered,
            PreorderStatus::Arrived => self.to_arrived,
            PreorderStatus::Fulfilled => self.to_fulfilled,
            PreorderStatus::Cancelled => self.to_cancelled,
        }
    }
}
