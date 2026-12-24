/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:04.658736
+ Revised: 	2026/12/24 12:22:04.658736
*/

//! Selkar's app. This crate only starts it on each platform.

// A release on Windows is a windowed program: no console opens beside it.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() {
    dioxus::launch(selkar_ui_workspace::Shell);
}
