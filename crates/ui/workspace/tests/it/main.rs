/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:48:11.936431
+ Revised: 	2026/12/24 12:48:11.936431
*/

//! The shell gives every screen its style, its language and its server.
#![cfg(not(target_arch = "wasm32"))]

use dioxus::prelude::*;
use selkar_ui_workspace::Shell;

#[tokio::test]
async fn the_shell_shows_the_home_screen_styled_and_in_a_language() {
    let mut dom = VirtualDom::new(Shell);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    for part in ["<style", "--ground", "<h1>Selkar</h1>"] {
        assert!(html.contains(part), "{part} is missing: {html}");
    }
    assert!(html.contains(r#"lang="gl""#) || html.contains(r#"lang="en""#), "{html}");
}
