<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 08:52:34.429175
+ Revised: 	2026/12/24 16:05:16.056887
-->

# dioxus-desktop 0.7.10, on newer window and web view crates

A copy of [dioxus-desktop](https://github.com/DioxusLabs/dioxus/tree/main/packages/desktop) 0.7.10 from crates.io (the
part of Dioxus that opens the window and its web view, on computers and phones; MIT OR Apache-2.0, by the Dioxus
authors), used through `[patch.crates-io]` in the workspace's `Cargo.toml`.

0.7.10 is held to `wry` 0.53 and `tao` 0.34, which bring in six crates that RustSec lists as unmaintained or unsound:
`fxhash`, `paste`, `proc-macro-error`, `glib` 0.18, `rand` 0.7 and `tao` itself. The copy uses the versions without
them. The changes:

- `Cargo.toml`: `tao` 0.38, `wry` 0.58, `muda` 0.22, `tray-icon` 0.29 and `global-hotkey` 0.11; `image` reads only PNG
  (its AVIF support needs `paste`), so `icon_from_memory` and `icon_from_path` take only that; the upstream tests and
  their dependencies are left out, and upstream's unused code on Android raises no warning.
- `src/webview.rs`: `ProtocolHandler`, taken from dioxus-desktop 0.8.0-alpha.4. `wry` wants handlers that any thread may
  call, and on Android no longer calls them one at a time; the handlers here can't run side by side, so a lock does that.
- `src/mobile.rs`: the Java side's functions moved from `WryActivity` to `Rust`, and `ndk_context` is given the activity
  again at each `onCreate`. `tao` now puts the application there.
- Outside this folder, `Dioxus.toml` adds `androidx.lifecycle:lifecycle-process`, which `wry`'s new activity uses.
- `src/app.rs` and `src/shortcut.rs`: the new shapes of a few menu, tray and shortcut types.

On a Dioxus upgrade: drop this folder and the patch entry if `cargo audit` is clean without them, and then check that
the Android entry point (`packaging/android/MainActivity.kt`) still starts the app. dioxus-desktop 0.8.0-alpha.4 still brings `glib` 0.18 and
`proc-macro-error`, through `tao` 0.37 and `wry` 0.57.
