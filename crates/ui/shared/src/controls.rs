/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 14:19:15.475495
+ Revised: 	2026/12/24 18:12:32.302844
*/

//! The controls.

use dioxus::prelude::*;
use selkar_accounts::Failure;

use crate::use_strings;

/// How much a button stands out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    /// The screen's one main action.
    Primary,
    /// Anything beside it.
    Plain,
    /// A way elsewhere, in text only.
    Link,
}

/// A button. Without `onclick` it sends the form it is in.
#[component]
pub fn Button(
    label: &'static str,
    weight: Weight,
    #[props(default)] disabled: bool,
    onclick: Option<EventHandler<()>>,
) -> Element {
    let class = match weight {
        Weight::Primary => "primary",
        Weight::Plain => "plain",
        Weight::Link => "link",
    };
    let kind = if onclick.is_some() { "button" } else { "submit" };
    let click = move |_| {
        if let Some(handler) = onclick {
            handler.call(());
        }
    };
    rsx! { button { class, r#type: kind, disabled, onclick: click, {label} } }
}

/// Leads back to the screen before, as "Back" or as `label`. A phone's own way back presses it too
/// (`packaging/android/MainActivity.kt`).
#[component]
pub fn Back(label: Option<&'static str>, #[props(default)] disabled: bool, onback: EventHandler<()>) -> Element {
    let label = label.unwrap_or(use_strings().preorders.back);
    rsx! {
        button { class: "link", r#type: "button", "data-back": "", disabled, onclick: move |_| onback.call(()), {label} }
    }
}

/// What a [`Field`] is for: it picks the keyboard and what a password manager fills in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    /// Plain words.
    Text,
    /// Your own name.
    Name,
    /// An email address.
    Email,
    /// The password of an account.
    Password,
    /// A password being made up.
    NewPassword,
    /// A whole number.
    Number,
    /// A price.
    Price,
    /// A day.
    Day,
    /// A day and a time.
    Moment,
    /// Words to look for.
    Search,
}

impl FieldKind {
    /// The input's type, and its `autocomplete`.
    fn attributes(self) -> (&'static str, &'static str) {
        match self {
            Self::Text => ("text", "off"),
            Self::Name => ("text", "name"),
            // not "email": the browser's own check would answer in its language, not the app's
            Self::Email => ("text", "username"),
            Self::Password => ("password", "current-password"),
            Self::NewPassword => ("password", "new-password"),
            Self::Number | Self::Price => ("text", "off"),
            Self::Day => ("date", "off"),
            Self::Moment => ("datetime-local", "off"),
            Self::Search => ("search", "off"),
        }
    }

    /// The keyboard a phone shows.
    fn keyboard(self) -> &'static str {
        match self {
            Self::Email => "email",
            Self::Number => "numeric",
            Self::Price => "decimal",
            _ => "text",
        }
    }
}

/// A line to write in, under its name.
///
/// The app only listens to it: writing `value` back at each letter would undo the letters typed meanwhile, on the
/// phones and computers where the page and the app take turns. Changing `value` elsewhere doesn't change what is shown.
#[component]
pub fn Field(
    label: &'static str,
    kind: FieldKind,
    value: Signal<String>,
    hint: Option<&'static str>,
    #[props(default)] disabled: bool,
) -> Element {
    let (input, autocomplete) = kind.attributes();
    rsx! {
        label { class: "field",
            span { {label} }
            input {
                r#type: input,
                inputmode: kind.keyboard(),
                disabled,
                autocomplete,
                autocapitalize: if kind == FieldKind::Email { "none" },
                initial_value: "{value.peek()}",
                oninput: move |event| value.set(event.value()),
            }
            if let Some(hint) = hint {
                small { {hint} }
            }
        }
    }
}

/// Several lines to write in, under their name.
#[component]
pub fn Area(label: &'static str, value: Signal<String>, #[props(default)] disabled: bool) -> Element {
    rsx! {
        label { class: "field",
            span { {label} }
            textarea { rows: 3, disabled, initial_value: "{value.peek()}", oninput: move |event| value.set(event.value()) }
        }
    }
}

/// One of a few options, each with its value and its name.
#[component]
pub fn Choice(
    label: &'static str,
    options: Vec<(&'static str, &'static str)>,
    value: Signal<String>,
    #[props(default)] disabled: bool,
) -> Element {
    rsx! {
        label { class: "field",
            span { {label} }
            select { disabled, onchange: move |event| value.set(event.value()),
                for (option, name) in options {
                    option { key: "{option}", value: option, selected: *value.peek() == option, {name} }
                }
            }
        }
    }
}

/// What went wrong, in place; nothing when nothing did.
#[component]
pub fn Problem(failure: Option<Failure>) -> Element {
    let texts = use_strings();
    rsx! {
        if let Some(failure) = failure {
            p { class: "problem", role: "alert", {texts.failure(failure)} }
        }
    }
}
