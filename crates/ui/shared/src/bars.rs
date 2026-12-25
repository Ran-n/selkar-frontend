/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 17:08:54.302499
+ Revised: 	2026/12/26 00:12:22.788677
*/

//! The phone's status and navigation bars, which the app draws behind. `packaging/android/MainActivity.kt` answers for
//! them; on every other system `SelkarBars` is missing and nothing happens.

use dioxus::prelude::*;
use selkar_device::Theme;

use crate::use_device;

/// Keeps the sizes of the bars in the page's `--bar-top` and `--bar-bottom`, which the style sheet pads with.
const SIZES: &str = "const bars = window.SelkarBars;
if (bars) {
  const fit = () => {
    const page = document.documentElement.style;
    page.setProperty('--bar-top', bars.top() + 'px');
    page.setProperty('--bar-bottom', bars.bottom() + 'px');
  };
  window.addEventListener('selkarbars', fit);
  matchMedia('(prefers-color-scheme: light)').addEventListener('change', () => window.barIcons?.());
  fit();
}";

/// Fits the page between the bars, and keeps their icons readable over it.
pub fn use_bars() {
    let device = use_device();
    use_effect(|| {
        document::eval(SIZES);
    });
    use_effect(move || {
        let light = match device.choices().theme {
            Theme::Dark => "false",
            Theme::Light => "true",
            Theme::System => "matchMedia('(prefers-color-scheme: light)').matches",
        };
        // the second frame comes after a paint, so the icons never change over a page that isn't there yet
        document::eval(&format!(
            "window.barIcons = () => window.SelkarBars?.icons({light}, {light}); \
             requestAnimationFrame(() => requestAnimationFrame(() => window.barIcons()));"
        ));
    });
}
