/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:33.504604
+ Revised: 	2026/12/24 15:15:33.504604
*/

//! The client against a stand-in server.
#![cfg(not(target_arch = "wasm32"))]

mod accounts;
mod connection;
mod preorders;
mod support;
mod vendors;
