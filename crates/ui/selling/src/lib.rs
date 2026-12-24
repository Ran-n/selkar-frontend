/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:37.473899
+ Revised: 	2026/12/24 15:15:37.473899
*/

//! For vendors: your shop, its preorders, and who gets the units.

mod allocation;
mod buyers;
mod form;
mod one;
mod preorders;
mod shop;
mod steps;

pub use shop::ShopScreen;

use dioxus::prelude::*;
use selkar_accounts::Failure;

/// What came of the last change to something, and how to note it. The page of the preorder holds it, because its parts
/// start again when the change arrives.
type Said = (Signal<Option<Failure>>, Callback<Option<Failure>>);
