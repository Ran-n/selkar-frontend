/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:07:04.031324
+ Revised: 	2026/12/26 00:30:55.339771
*/

//! What a person sees before they are signed in: the icon's cart, the name and one line over whatever they can do there. The
//! cart's wheel turns while something is under way.

use dioxus::prelude::*;

use crate::use_strings;

/// The drawings the icon files are made from too (packaging/icons/draw.py).
const CART: &str = include_str!("../../../../packaging/icons/icon.svg");
const NAME: &str = include_str!("../../../../packaging/icons/wordmark.svg");

const GEAR: &str = "M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0M10.3 3h3.4l.5 2.6 1.6.9 2.5-.9 1.7 3-2 1.7v1.9l2 1.7-1.7 3-2.5-.9-1.6.9-.5 2.6h-3.4l-.5-2.6-1.6-.9-2.5.9-1.7-3 2-1.7v-1.9l-2-1.7 1.7-3 2.5.9 1.6-.9z";
const CLOSE: &str = "M6 6l12 12M18 6L6 18";

/// A drawing without the comment its file starts with.
fn drawing(file: &'static str) -> &'static str {
    file.find("<svg").map_or(file, |start| &file[start..])
}

/// The way to the settings, and back.
#[component]
fn Corner(mut is_open: Signal<bool>) -> Element {
    let texts = use_strings();
    let (name, drawing) = if is_open() {
        (texts.preorders.back, CLOSE)
    } else {
        (texts.settings.settings, GEAR)
    };
    rsx! {
        button {
            r#type: "button",
            class: "corner",
            title: name,
            aria_label: name,
            // Android's Back presses it (packaging/android/MainActivity.kt)
            "data-back": if is_open() { "" },
            onclick: move |_| is_open.toggle(),
            svg { view_box: "0 0 24 24", width: "24", height: "24", "aria-hidden": "true",
                path { d: drawing }
            }
        }
    }
}

/// The first screen around `children`; `moving` while the server is waited for. A press on its corner puts `settings` in
/// their place, on every one of these screens: somebody whose app is too old for the server can always update it.
#[component]
pub fn Entrance(moving: bool, settings: Element, children: Element) -> Element {
    let texts = use_strings();
    let is_open = use_signal(|| false);
    rsx! {
        main { class: "entrance", "data-moving": moving,
            Corner { is_open }
            if is_open() {
                {settings}
            } else {
                div { class: "cart", "aria-hidden": "true", dangerous_inner_html: drawing(CART) }
                h1 { dangerous_inner_html: drawing(NAME) }
                p { class: "soft", {texts.tagline} }
                {children}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drawing_starts_at_its_picture() {
        for file in [CART, NAME] {
            assert!(drawing(file).starts_with("<svg"));
        }
        for part in ["class=\"wheel\"", "fill=\"#f1ece1\"", "stroke=\"#f1ece1\""] {
            assert!(drawing(CART).contains(part), "the style sheet looks for {part}");
        }
    }
}
