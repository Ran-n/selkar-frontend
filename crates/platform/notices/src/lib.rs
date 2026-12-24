/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:46:32.919178
+ Revised: 	2026/12/24 16:57:32.715188
*/

//! Notices outside the app. Computers show the ones that come while the app runs; Android gets pushes, even with the app
//! closed, and shows them itself (packaging/android/MainActivity.kt). The web has only the list.

mod tapped;

#[cfg(target_os = "android")]
#[path = "android.rs"]
mod system;
#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
#[path = "computer.rs"]
mod system;
#[cfg(target_arch = "wasm32")]
#[path = "web.rs"]
mod system;

pub use system::{PUSHES, SHOWS, ask, show, start, stop, tapped, token};
pub use tapped::Tapped;
