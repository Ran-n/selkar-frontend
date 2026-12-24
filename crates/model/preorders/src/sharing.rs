/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:36.527510
+ Revised: 	2026/12/24 15:15:36.527510
*/

//! Ways to share out the units of a closed preorder. The server decides what is allowed; this fills in the vendor's form
//! and says early when it won't fit.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use serde::Serialize;

use crate::Reservation;

/// How many units one sign-up gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Grant {
    /// The sign-up's number.
    pub reservation: i64,
    /// Its units.
    pub quantity: i32,
}

/// How the units written compare with the ones there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Room {
    /// There is no limit.
    Endless,
    /// They fit, with this many left.
    Left(i64),
    /// They are this many too many.
    Over(i64),
    /// Priority alone goes over by this many, which is allowed: the vendor gets more.
    Priority(i64),
}

impl Room {
    /// Whether the server would take it.
    #[must_use]
    pub fn fits(self) -> bool {
        !matches!(self, Self::Over(_))
    }
}

/// The units a sign-up starts from: all for priority, else what it was granted, because a grant never goes down.
fn least(reservation: &Reservation) -> i32 {
    if reservation.had_priority {
        reservation.requested_quantity
    } else {
        reservation.granted_quantity.unwrap_or(0)
    }
}

fn units(quantities: impl Iterator<Item = i32>) -> i64 {
    quantities.map(i64::from).sum()
}

/// Compares `quantities`, one per sign-up in the same order, with the total.
#[must_use]
pub fn room(total: Option<i32>, held: &[Reservation], quantities: &[i32]) -> Room {
    let Some(total) = total else { return Room::Endless };
    let left = i64::from(total) - units(quantities.iter().copied());
    let is_raised = held
        .iter()
        .zip(quantities)
        .any(|(each, quantity)| *quantity > least(each));
    match left {
        0.. => Room::Left(left),
        _ if is_raised => Room::Over(-left),
        _ => Room::Priority(-left),
    }
}

/// Everyone's units in the order they signed up, until there are none left.
#[must_use]
pub fn in_order(total: Option<i32>, held: &[Reservation]) -> Vec<i32> {
    let mut left = left(total, held);
    let give = |each: &Reservation| {
        let start = least(each);
        let more = (each.requested_quantity - start).min(i32::try_from(left).unwrap_or(i32::MAX));
        left -= i64::from(more);
        start + more
    };
    held.iter().map(give).collect()
}

/// One unit at a time to whoever has the fewest, the first to sign up first, until there are none left.
#[must_use]
pub fn evenly(total: Option<i32>, held: &[Reservation]) -> Vec<i32> {
    let mut quantities: Vec<i32> = held.iter().map(least).collect();
    let mut left = left(total, held);
    let hungry = |(place, quantity): (usize, i32)| {
        (quantity < held[place].requested_quantity).then_some(Reverse((quantity, place)))
    };
    let mut queue: BinaryHeap<_> = quantities.iter().copied().enumerate().filter_map(hungry).collect();
    while left > 0
        && let Some(Reverse((quantity, place))) = queue.pop()
    {
        quantities[place] = quantity + 1;
        left -= 1;
        queue.extend(hungry((place, quantity + 1)));
    }
    quantities
}

/// The units nobody has yet. Without a total, enough for everyone.
fn left(total: Option<i32>, held: &[Reservation]) -> i64 {
    let given = units(held.iter().map(least));
    let all = units(held.iter().map(|each| each.requested_quantity));
    (total.map_or(all, i64::from) - given).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Link, ReservationStatus};

    fn asks(requested: i32) -> Reservation {
        Reservation {
            id: 1,
            preorder: Link::Id(1),
            buyer_account: Link::Id(1),
            requested_quantity: requested,
            granted_quantity: None,
            had_priority: false,
            status: ReservationStatus::Requested,
            note: None,
            created_at: jiff::Timestamp::UNIX_EPOCH,
        }
    }

    fn priority(requested: i32) -> Reservation {
        Reservation {
            had_priority: true,
            ..asks(requested)
        }
    }

    fn has(requested: i32, granted: i32) -> Reservation {
        Reservation {
            granted_quantity: Some(granted),
            ..asks(requested)
        }
    }

    #[test]
    fn unit_the_first_come_first_after_priority() {
        let held = [asks(4), asks(4), priority(3)];
        assert_eq!(in_order(Some(8), &held), [4, 1, 3]);
        assert_eq!(in_order(None, &held), [4, 4, 3]);
        assert_eq!(in_order(Some(2), &held), [0, 0, 3]);
    }

    #[test]
    fn unit_an_even_share_never_lowers_a_grant() {
        assert_eq!(evenly(Some(8), &[asks(4), asks(1), asks(9)]), [4, 1, 3]);
        assert_eq!(evenly(Some(6), &[has(4, 3), asks(4), priority(1)]), [3, 2, 1]);
        assert_eq!(evenly(None, &[asks(2), asks(7)]), [2, 7]);
        assert_eq!(evenly(Some(3), &[]), Vec::<i32>::new());
    }

    #[test]
    fn unit_only_raising_past_the_total_is_too_much() {
        let held = [has(4, 2), priority(3)];
        assert_eq!(room(None, &held, &[4, 3]), Room::Endless);
        assert_eq!(room(Some(6), &held, &[2, 3]), Room::Left(1));
        assert_eq!(room(Some(6), &held, &[4, 3]), Room::Over(1));
        assert_eq!(room(Some(4), &held, &[2, 3]), Room::Priority(1));
        assert!(room(Some(4), &held, &[2, 3]).fits() && !room(Some(4), &held, &[3, 3]).fits());
    }
}
