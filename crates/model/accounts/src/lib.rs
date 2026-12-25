/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:08:11.295246
+ Revised: 	2026/12/25 17:58:48.429721
*/

//! Accounts and shops as the server tells them, what can go wrong with a request, and where the sign-in token is kept.

mod failure;

pub use failure::{Failure, Refusal, StoreFailure};

use serde::{Deserialize, Serialize};

/// The type of an account. Only an admin changes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountKind {
    /// Gets what the vendor grants.
    Standard,
    /// The first to get units and the last to lose them.
    Priority,
}

impl AccountKind {
    /// The other kind.
    #[must_use]
    pub fn other(self) -> Self {
        match self {
            Self::Standard => Self::Priority,
            Self::Priority => Self::Standard,
        }
    }
}

/// An account.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Account {
    /// Its number.
    pub id: i64,
    /// The address it signs in with.
    pub email: String,
    /// The name others see.
    pub display_name: String,
    /// Whether it approves shops and changes account types.
    pub is_admin: bool,
}

/// An account as admins see it. Nobody else is told its type, not even its owner.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct WholeAccount {
    /// What its owner sees too.
    #[serde(flatten)]
    pub account: Account,
    /// Its type.
    pub kind: AccountKind,
}

/// Where a shop's application stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VendorStatus {
    /// Waiting for an admin.
    Pending,
    /// Others see it, and it may publish.
    Approved,
    /// Refused; editing it applies again.
    Rejected,
    /// Hidden for now.
    Suspended,
}

/// A shop, as its owner and the admins see it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Vendor {
    /// Its number.
    pub id: i64,
    /// Its name.
    pub name: String,
    /// What it says about itself.
    pub description: String,
    /// Where its application stands.
    pub status: VendorStatus,
    /// What the admin said about it.
    pub status_note: Option<String>,
}

/// Where the sign-in token is kept between runs.
pub trait TokenStore: Send + Sync {
    /// The token, if there is one.
    fn read(&self) -> Result<Option<String>, StoreFailure>;
    /// Keeps the token instead of any other.
    fn write(&self, token: &str) -> Result<(), StoreFailure>;
    /// Forgets the token.
    fn forget(&self) -> Result<(), StoreFailure>;
}
