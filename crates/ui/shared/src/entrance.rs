/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:07:04.031324
+ Revised: 	2026/12/26 00:12:22.814283
*/

//! What a person sees before they are signed in: the icon's cart, the name and one line over whatever they can do there. The
//! cart's wheel turns while something is under way.

use dioxus::prelude::*;

use crate::use_strings;

/// The drawings the icon files are made from too (packaging/icons/draw.py).
const CART: &str = include_str!("../../../../packaging/icons/icon.svg");
const NAME: &str = include_str!("../../../../packaging/icons/wordmark.svg");

/// A drawing without the comment its file starts with.
fn drawing(file: &'static str) -> &'static str {
    file.find("<svg").map_or(file, |start| &file[start..])
}

/// The first screen around `children`, with `corner` in its corner; `moving` while the server is waited for.
#[component]
pub fn Entrance(moving: bool, corner: Option<Element>, children: Element) -> Element {
    let texts = use_strings();
    rsx! {
        main { class: "entrance", "data-moving": moving,
            {corner}
            div { class: "cart", "aria-hidden": "true", dangerous_inner_html: drawing(CART) }
            h1 { dangerous_inner_html: drawing(NAME) }
            p { class: "soft", {texts.tagline} }
            {children}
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
