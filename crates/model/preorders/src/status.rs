/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:36.574280
+ Revised: 	2026/12/24 15:15:36.574280
*/

//! Where preorders and sign-ups stand.

use serde::{Deserialize, Serialize};

/// Where a preorder stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PreorderStatus {
    /// Only its vendor sees it.
    Draft,
    /// Buyers sign up.
    Open,
    /// The vendor shares out the units.
    Closed,
    /// The units are on their way.
    Ordered,
    /// The units are at the vendor's.
    Arrived,
    /// Everyone has theirs.
    Fulfilled,
    /// It won't happen.
    Cancelled,
}

impl PreorderStatus {
    /// Every status, in order.
    pub const ALL: [Self; 7] = [
        Self::Draft,
        Self::Open,
        Self::Closed,
        Self::Ordered,
        Self::Arrived,
        Self::Fulfilled,
        Self::Cancelled,
    ];

    /// Its name in the API.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Open => "open",
            Self::Closed => "closed",
            Self::Ordered => "ordered",
            Self::Arrived => "arrived",
            Self::Fulfilled => "fulfilled",
            Self::Cancelled => "cancelled",
        }
    }

    /// The status with that name.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|status| status.as_str() == name)
    }

    /// Whether moving there can't be undone, so the vendor is asked first.
    #[must_use]
    pub fn is_final(self) -> bool {
        matches!(self, Self::Fulfilled | Self::Cancelled)
    }

    /// Whether a priority account can still sign up although sign-ups are closed.
    #[must_use]
    pub fn takes_priority(self) -> bool {
        matches!(self, Self::Closed | Self::Ordered | Self::Arrived)
    }
}

/// Where a sign-up stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReservationStatus {
    /// The vendor hasn't decided.
    Requested,
    /// The buyer gets units.
    Granted,
    /// The buyer gets none, for now.
    Refused,
    /// The buyer didn't want the units.
    DeclinedByBuyer,
    /// The buyer left.
    CancelledByBuyer,
    /// The vendor cancelled it.
    CancelledByVendor,
    /// The buyer has the units.
    Collected,
}

impl ReservationStatus {
    /// Whether the vendor can still decide about it.
    #[must_use]
    pub fn is_open(self) -> bool {
        matches!(self, Self::Requested | Self::Granted | Self::Refused)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_names_are_the_ones_of_the_api() {
        for status in PreorderStatus::ALL {
            assert_eq!(PreorderStatus::parse(status.as_str()), Some(status));
            assert_eq!(serde_json::to_value(status).unwrap(), status.as_str());
        }
        assert_eq!(PreorderStatus::parse(""), None);
    }

    #[test]
    fn unit_only_final_moves_are_asked_about_and_only_late_ones_take_priority() {
        use PreorderStatus::{Arrived, Cancelled, Closed, Fulfilled, Ordered};
        for status in PreorderStatus::ALL {
            assert_eq!(status.is_final(), [Fulfilled, Cancelled].contains(&status));
            assert_eq!(status.takes_priority(), [Closed, Ordered, Arrived].contains(&status));
        }
        assert!(ReservationStatus::Refused.is_open() && !ReservationStatus::Collected.is_open());
    }
}
