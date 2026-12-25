/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:46:32.073682
+ Revised: 	2026/12/25 17:58:48.702348
*/

//! The things people are told about.

use serde::{Deserialize, Serialize};

/// Where an entry leads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leads {
    /// To the preorder the reader signed up for.
    SignUp,
    /// To the reader's own preorder.
    OwnPreorder,
    /// To the reader's shop.
    Shop,
    /// To the shops that wait for an admin.
    Admin,
    /// Nowhere.
    Nowhere,
}

/// What happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationKind {
    /// You get all the units you asked for.
    Granted,
    /// You get some of them.
    GrantedPartly,
    /// You get none.
    Refused,
    /// You get another number of units than you were told before.
    ShareChanged,
    /// The shop cancelled your sign-up.
    SignUpCancelled,
    /// The shop ordered your units.
    Ordered,
    /// They are at the shop.
    Arrived,
    /// The preorder won't happen.
    PreorderCancelled,
    /// Your preorder closed itself.
    SignUpsClosed,
    /// A buyer of yours declined.
    Declined,
    /// Your shop may publish.
    ShopApproved,
    /// Your application was refused.
    ShopRejected,
    /// Your shop was hidden.
    ShopSuspended,
    /// A shop waits for an admin.
    NewApplication,
    /// Something this version of the app doesn't know.
    #[serde(other)]
    Other,
}

impl NotificationKind {
    /// Every kind the app knows, by whom it is for.
    pub const ALL: [Self; 14] = [
        Self::Granted,
        Self::GrantedPartly,
        Self::Refused,
        Self::ShareChanged,
        Self::SignUpCancelled,
        Self::Ordered,
        Self::Arrived,
        Self::PreorderCancelled,
        Self::SignUpsClosed,
        Self::Declined,
        Self::ShopApproved,
        Self::ShopRejected,
        Self::ShopSuspended,
        Self::NewApplication,
    ];

    /// Its name in the API.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Granted => "granted",
            Self::GrantedPartly => "granted_partly",
            Self::Refused => "refused",
            Self::ShareChanged => "share_changed",
            Self::SignUpCancelled => "sign_up_cancelled",
            Self::Ordered => "ordered",
            Self::Arrived => "arrived",
            Self::PreorderCancelled => "preorder_cancelled",
            Self::SignUpsClosed => "sign_ups_closed",
            Self::Declined => "declined",
            Self::ShopApproved => "shop_approved",
            Self::ShopRejected => "shop_rejected",
            Self::ShopSuspended => "shop_suspended",
            Self::NewApplication => "new_application",
            Self::Other => "other",
        }
    }

    /// The kind with that name.
    #[must_use]
    pub fn parse(name: &str) -> Self {
        let known = Self::ALL.into_iter().find(|kind| kind.as_str() == name);
        known.unwrap_or(Self::Other)
    }

    /// Where its entry leads.
    #[must_use]
    pub fn leads(self) -> Leads {
        match self {
            Self::Granted
            | Self::GrantedPartly
            | Self::Refused
            | Self::ShareChanged
            | Self::SignUpCancelled
            | Self::Ordered
            | Self::Arrived
            | Self::PreorderCancelled => Leads::SignUp,
            Self::SignUpsClosed | Self::Declined => Leads::OwnPreorder,
            Self::ShopApproved | Self::ShopRejected | Self::ShopSuspended => Leads::Shop,
            Self::NewApplication => Leads::Admin,
            Self::Other => Leads::Nowhere,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_names_are_the_ones_the_api_uses() {
        for kind in NotificationKind::ALL {
            assert_eq!(serde_json::to_value(kind).unwrap(), kind.as_str());
            assert_eq!(NotificationKind::parse(kind.as_str()), kind);
            assert_ne!(kind.leads(), Leads::Nowhere);
        }
        assert_eq!(NotificationKind::parse("brand_new"), NotificationKind::Other);
    }
}
