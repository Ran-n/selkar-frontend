/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:38.273875
+ Revised: 	2026/12/24 15:36:27.135617
*/

//! What the person chose, kept between runs: filters, searches and the screen they were on. The page's own storage holds
//! it on every platform, because the app is a page on every platform. Nothing secret goes in.

use std::collections::BTreeMap;

use dioxus::prelude::*;

use crate::use_account;

const LOAD: &str = "return localStorage.getItem('selkar');";

/// The choices, each under its name.
pub type Kept = BTreeMap<String, String>;

/// The choices; `None` until they are read.
#[derive(Clone, Copy)]
pub struct Memory(Signal<Option<Kept>>);

impl Memory {
    /// Whether they are read, so the screens can start from them.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        self.0.read().is_some()
    }
}

/// Reads the choices once, for every screen below, unless they are given. Without storage the app starts from its
/// defaults.
pub fn use_memory(given: Option<Kept>) -> Memory {
    let mut memory = use_context_provider(|| Memory(Signal::new(given)));
    use_future(move || async move {
        if memory.0.peek().is_some() {
            return;
        }
        let read = document::eval(LOAD).join::<Option<String>>().await;
        let read = read.inspect_err(|error| tracing::info!(target: "selkar::memory", %error, "no storage here"));
        let kept = read.ok().flatten().and_then(|text| serde_json::from_str(&text).ok());
        memory.0.set(Some(kept.unwrap_or_default()));
    });
    memory
}

/// A choice that is the same at the next start. `name` names it, and `default` holds until one is made. Each account on
/// a device has its own.
pub fn use_remembered(name: &'static str, default: &'static str) -> Signal<String> {
    let mut memory = use_context::<Memory>();
    let account = use_account().map(|account| account.id);
    let key = use_hook(|| CopyValue::new(format!("{}.{name}", account.unwrap_or_default())));
    let value = use_signal(|| {
        let kept = memory.0.peek();
        let kept = kept.as_ref().and_then(|kept| kept.get(&*key.read()));
        kept.cloned().unwrap_or_else(|| default.to_owned())
    });
    use_effect(move || {
        let now = value();
        let before = memory
            .0
            .peek()
            .as_ref()
            .and_then(|kept| kept.get(&*key.read()).cloned());
        if before.unwrap_or_else(|| default.to_owned()) == now {
            return;
        }
        let mut kept = memory.0.peek().clone().unwrap_or_default();
        kept.insert(key.read().clone(), now);
        let text = serde_json::json!(serde_json::json!(kept).to_string());
        memory.0.set(Some(kept));
        document::eval(&format!("localStorage.setItem('selkar', {text});"));
    });
    value
}
