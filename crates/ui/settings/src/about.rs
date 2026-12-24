/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 08:00:40.030634
+ Revised: 	2026/12/24 18:12:32.129957
*/

//! Who made the app, under what terms, and where to find the rest.

use dioxus::prelude::*;
use selkar_i18n::fill;
use selkar_ui_shared::{show_file, use_strings};

const ICON: Asset = asset!("/assets/icon.png");
const BREREN: Asset = asset!("/assets/breren-logo.svg");
/// The licence's version, as the LICENSE file names it.
const LICENCE_VERSION: &str = "2.1";
const SOURCE: &str = "https://github.com/Ran-n/selkar-frontend";
const CONTACT: &str = "mailto:ran.hash@proton.me";
/// The licences of the crates inside the app; `packaging/licences/make.sh` writes it.
const THIRD_PARTY: &str = include_str!("../assets/third-party-licences.txt");

/// The About card.
#[component]
pub fn About() -> Element {
    let texts = use_strings();
    let words = &texts.settings;
    let mut saved = use_signal(|| None::<Option<String>>);
    let third_party = move |_| async move {
        saved.set(Some(show_file("selkar-licences.txt", THIRD_PARTY).await));
    };
    let made = option_env!("SELKAR_RELEASE_TARGET").unwrap_or(words.from_source);
    let page = |path: &str| format!("{SOURCE}/{path}");
    let links = [
        (words.source_code, SOURCE.to_owned()),
        (words.releases, page("releases")),
        (words.changelog, page("blob/main/CHANGELOG.md")),
        (words.report, page("issues")),
    ];
    rsx! {
        section { class: "card about", aria_label: words.about,
            img { class: "icon", src: ICON, alt: "" }
            h2 { "Selkar" }
            p { {texts.tagline} }
            small { {fill(words.version, &[env!("CARGO_PKG_VERSION")])} " · {made}" }
            a { href: "https://breren.com", target: "_blank", aria_label: "Breren", img { class: "logo", src: BREREN, alt: "" } }
            a { href: CONTACT, target: "_blank", {fill(words.made_by, &["Ran#"])} }
            div { class: "links",
                a { href: page("blob/main/LICENSE"), target: "_blank", {fill(words.licence, &[LICENCE_VERSION])} }
                for (name, address) in links {
                    a { key: "{address}", href: "{address}", target: "_blank", {name} }
                }
                button { r#type: "button", onclick: third_party, {words.third_party} }
            }
            if let Some(place) = saved() {
                small { role: "status",
                    {place.map_or_else(|| words.not_saved.to_owned(), |place| fill(words.saved, &[&place]))}
                }
            }
        }
    }
}
