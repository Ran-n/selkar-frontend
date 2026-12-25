/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:08:12.429605
+ Revised: 	2026/12/25 16:08:12.429605
*/

//! The bridge to the running Android activity: it lends a closure the JNI environment and the activity, so callers never
//! touch raw pointers. Empty on other systems.

#[cfg(target_os = "android")]
mod bridge;

#[cfg(target_os = "android")]
pub use bridge::{JniError, with_activity};
