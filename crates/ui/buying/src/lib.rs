/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:36.891004
+ Revised: 	2026/12/24 15:15:36.891004
*/

//! For buyers: finding preorders, signing up, and following your sign-ups.

mod browse;
mod mine;
mod one;
mod quantity;
mod sign_up;

pub use browse::Browse;
pub use mine::Mine;
pub use one::PreorderPage;

/// How many entries a list starts with, and how many more each time.
const STEP: usize = 20;
