/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:07:04.031324
+ Revised: 	2026/12/25 16:18:55.608772
*/

//! What a person sees before they are signed in: the name, what the app is for and how it goes, around whatever they
//! can do there. The cart is the app's icon, whose wheel turns while something is under way.

use dioxus::prelude::*;

use crate::use_strings;

/// The drawings the icon files are made from too (packaging/icons/draw.py).
const CART: &str = include_str!("../../../../packaging/icons/icon.svg");
const NAME: &str = include_str!("../../../../packaging/icons/wordmark.svg");

/// A drawing without the comment its file starts with.
fn drawing(file: &'static str) -> &'static str {
    file.find("<svg").map_or(file, |start| &file[start..])
}

/// The first screen around `children`; `moving` while the server is waited for.
#[component]
pub fn Entrance(moving: bool, children: Element) -> Element {
    let texts = use_strings();
    rsx! {
        main { class: "entrance", "data-moving": moving,
            header { class: "hail",
                h1 { dangerous_inner_html: drawing(NAME) }
                p { {texts.tagline} }
            }
            div { class: "cart", "aria-hidden": "true", dangerous_inner_html: drawing(CART) }
            div { class: "way-in", {children} }
            ol { class: "steps",
                for (name , what) in texts.steps {
                    li { key: "{name}",
                        strong { {name} }
                        span { {what} }
                    }
                }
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
        assert!(drawing(CART).contains("class=\"wheel\""), "the style sheet turns it");
    }
}
