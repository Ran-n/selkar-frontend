/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:46:33.563913
+ Revised: 	2026/12/24 16:05:17.488300
*/

//! What the account is told: the bell with how many are unread, the list behind it, and which kinds reach the phone and
//! the computer.

mod bell;
mod choice;
mod list;
mod outside;
mod watch;

pub use bell::Bell;
pub use list::Notices;
pub use watch::{Opened, Watch, use_watch};
