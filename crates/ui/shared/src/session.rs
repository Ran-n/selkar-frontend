/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:08:19.371693
+ Revised: 	2026/12/25 16:08:19.371693
*/

//! Who is signed in. The shell provides it; a screen that learns the sign-in has ended says so here.

use dioxus::prelude::*;
use selkar_accounts::{Account, Failure};

/// What is known about the sign-in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignedIn {
    /// The server hasn't answered yet, or can't be reached.
    Unknown,
    /// Nobody. `true` when a sign-in ended by itself, so the screen says why.
    Nobody(bool),
    /// This account.
    As(Account),
}

/// The shell's signal.
#[must_use]
pub fn use_signed_in() -> Signal<SignedIn> {
    use_context()
}

/// The signed-in account, on screens that are only shown with one.
#[must_use]
pub fn use_account() -> Option<Account> {
    match &*use_signed_in().read() {
        SignedIn::As(account) => Some(account.clone()),
        _ => None,
    }
}

/// The last thing that went wrong on a screen, and how to note one: an ended sign-in leads back to signing in.
#[must_use]
pub fn use_failure() -> (Signal<Option<Failure>>, Callback<Option<Failure>>) {
    let mut signed_in = use_signed_in();
    let mut shown = use_signal(|| None);
    let note = use_callback(move |failure| {
        if failure == Some(Failure::SignedOut) {
            signed_in.set(SignedIn::Nobody(true));
        }
        shown.set(failure);
    });
    (shown, note)
}
