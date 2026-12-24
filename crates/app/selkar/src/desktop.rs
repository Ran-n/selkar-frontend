/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:21:53.687245
+ Revised: 	2026/12/24 20:52:53.204094
*/

//! The desktop's start and end: the window, and the updater's last step once it has closed.

use std::path::PathBuf;
use std::process::ExitCode;

use dioxus::desktop::tao::event::Event;
use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
use dioxus::prelude::*;
use selkar_desktop::{RunningMark, offer_page, system_is_dark};
use selkar_device::{Choices, Theme};
use selkar_locale::device_language;
use selkar_ui_workspace::Shell;

use crate::bundle::use_appended_assets;

/// Where Microsoft gives the web view out.
const WEB_VIEW_PAGE: &str = "https://developer.microsoft.com/microsoft-edge/webview2/#download";

/// Does what the command line asks, else opens the app.
pub fn start() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    match args.next() {
        // `Selkar 0.1.0`, for the installer's test and whoever asks
        Some(arg) if arg == "--version" => say_version(),
        // the updater's own run as an administrator, before any window or file of the app
        Some(arg) if arg == selkar_updater::REPLACE_FLAG => {
            return selkar_updater::replace_installed(args.next().map(PathBuf::from));
        }
        _ => open(),
    }
    ExitCode::SUCCESS
}

/// Opens the app in a phone-shaped window without a menu bar. The web view keeps its own files beside the app's data.
fn open() {
    // a few Windows 10 computers lack it, and nothing of the app can show without it
    if let Err(err) = dioxus::desktop::wry::webview_version() {
        tracing::error!(%err, "there is no web view");
        let words = Choices::read()
            .lang
            .unwrap_or_else(device_language)
            .strings()
            .updates
            .no_web_view;
        offer_page(selkar_updater::APP_DISPLAY, words, WEB_VIEW_PAGE);
        return;
    }
    // held until the process ends: the installer waits for it, and never replaces a running copy
    let _mark = RunningMark::hold().inspect_err(|err| tracing::warn!(%err, "the installer can't see this copy"));
    selkar_ui_updates::close_with(|| dioxus::desktop::window().close());
    let background = background();
    let config = Config::new()
        .with_window(window().with_background_color(background))
        .with_background_color(background)
        .with_menu(None)
        .with_custom_event_handler(|event, _| {
            if matches!(event, Event::LoopDestroyed) {
                selkar_ui_updates::closed();
            }
        });
    let config = match selkar_paths::data_dir() {
        Ok(dir) => config.with_data_directory(dir.join("webview")),
        Err(err) => {
            tracing::warn!(%err, "the web view keeps its files in its default folder");
            config
        }
    };
    dioxus::LaunchBuilder::desktop().with_cfg(config).launch(Root);
}

/// What the window and its web view paint until the first screen is drawn, white otherwise: the page's own colour (`--ground`
/// in theme.css and dark.css), in the look chosen for this device.
fn background() -> (u8, u8, u8, u8) {
    let dark = match Choices::read().theme {
        Theme::Dark => true,
        Theme::Light => false,
        Theme::System => system_is_dark(),
    };
    if dark {
        (0x19, 0x17, 0x13, 0xff)
    } else {
        (0xf4, 0xf1, 0xea, 0xff)
    }
}

/// `SELKAR_HIDDEN_WINDOW`, as the app runs or as it was built, keeps a debug build's window off the screen, for the tests.
fn window() -> WindowBuilder {
    let asked = std::env::var_os("SELKAR_HIDDEN_WINDOW").is_some() || option_env!("SELKAR_HIDDEN_WINDOW").is_some();
    let hidden = cfg!(debug_assertions) && asked;
    WindowBuilder::new()
        .with_title("Selkar")
        .with_visible(!hidden)
        .with_inner_size(LogicalSize::new(460.0, 860.0))
        .with_min_inner_size(LogicalSize::new(340.0, 560.0))
}

#[component]
fn Root() -> Element {
    use_appended_assets();
    rsx! { Shell {} }
}

#[expect(clippy::print_stdout, reason = "whoever asks for the version reads it there")]
fn say_version() {
    println!("{} {}", selkar_updater::APP_DISPLAY, selkar_updater::current_version());
}
