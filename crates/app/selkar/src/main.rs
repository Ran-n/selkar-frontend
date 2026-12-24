/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:04.658736
+ Revised: 	2026/12/24 20:52:53.341215
*/

//! Selkar's app. This crate only starts it on each platform.

// A release on Windows is a windowed program: no console opens beside it.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(all(feature = "desktop", not(any(target_arch = "wasm32", target_os = "android"))))]
mod bundle;
#[cfg(all(feature = "desktop", not(any(target_arch = "wasm32", target_os = "android"))))]
mod desktop;

#[cfg(all(feature = "desktop", not(any(target_arch = "wasm32", target_os = "android"))))]
fn main() -> std::process::ExitCode {
    desktop::start()
}

#[cfg(not(all(feature = "desktop", not(any(target_arch = "wasm32", target_os = "android")))))]
fn main() {
    dioxus::launch(selkar_ui_workspace::Shell);
}
