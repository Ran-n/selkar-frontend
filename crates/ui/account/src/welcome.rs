/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 17:08:46.569059
+ Revised: 	2026/12/26 00:12:22.629541
*/

//! The first screen without a sign-in: sign in, or make an account.

use dioxus::prelude::*;
use selkar_accounts::{Account, Failure};
use selkar_backend_client::Backend;
use selkar_ui_shared::{Button, Entrance, Field, FieldKind, Problem, SignedIn, Weight, use_signed_in, use_strings};

const GEAR: &str = "M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0M10.3 3h3.4l.5 2.6 1.6.9 2.5-.9 1.7 3-2 1.7v1.9l2 1.7-1.7 3-2.5-.9-1.6.9-.5 2.6h-3.4l-.5-2.6-1.6-.9-2.5.9-1.7-3 2-1.7v-1.9l-2-1.7 1.7-3 2.5.9 1.6-.9z";
const CLOSE: &str = "M6 6l12 12M18 6L6 18";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    In,
    Up,
}

/// What is written in the form. It stays when the person changes from one way to the other.
#[derive(Clone, Copy)]
struct Written {
    way: Signal<Way>,
    email: Signal<String>,
    display_name: Signal<String>,
    password: Signal<String>,
}

impl Written {
    async fn send(self, backend: Backend) -> Result<Account, Failure> {
        let (email, password) = (self.email.peek().clone(), self.password.peek().clone());
        if *self.way.peek() == Way::In {
            return backend.sign_in(&email, &password).await;
        }
        let display_name = self.display_name.peek().clone();
        backend.sign_up(&email, &display_name, &password).await
    }
}

/// The way to the settings, in the corner of the first screen, and back.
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

/// Signing in, or making an account. The settings, which are `children`, take the screen while they are open; what
/// is written stays.
#[component]
pub fn Welcome(children: Element) -> Element {
    let texts = use_strings();
    let backend = use_context::<Backend>();
    let mut signed_in = use_signed_in();
    let mut form = Written {
        way: use_signal(|| Way::In),
        email: use_signal(String::new),
        display_name: use_signal(String::new),
        password: use_signal(String::new),
    };
    let ended = *signed_in.peek() == SignedIn::Nobody(true);
    let mut failure = use_signal(|| ended.then_some(Failure::SignedOut));
    let mut busy = use_signal(|| false);
    let is_set_up = use_signal(|| false);
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let backend = backend.clone();
        async move {
            if busy.replace(true) {
                return;
            }
            match form.send(backend).await {
                Ok(account) => signed_in.set(SignedIn::As(account)),
                Err(reason) => failure.set(Some(reason)),
            }
            busy.set(false);
        }
    };
    let change = move |way| {
        failure.set(None);
        form.way.set(way);
    };
    let is_new = (form.way)() == Way::Up;
    let (title, other, other_way) = match (form.way)() {
        Way::In => (texts.sign_in, texts.to_sign_up, Way::Up),
        Way::Up => (texts.sign_up, texts.to_sign_in, Way::In),
    };
    let (password, hint) = match (form.way)() {
        Way::In => (FieldKind::Password, None),
        Way::Up => (FieldKind::NewPassword, Some(texts.password_hint)),
    };
    let mut change = change;
    if is_set_up() {
        return rsx! {
            main { class: "entrance",
                Corner { is_open: is_set_up }
                {children}
            }
        };
    }
    rsx! {
        Entrance { moving: busy(), corner: rsx! { Corner { is_open: is_set_up } },
            form { "aria-label": title, onsubmit: submit,
                if is_new {
                    Field { label: texts.display_name, kind: FieldKind::Name, value: form.display_name }
                }
                Field { label: texts.email, kind: FieldKind::Email, value: form.email }
                Field { key: "{is_new}", label: texts.password, kind: password, value: form.password, hint }
                Problem { failure: failure() }
                Button { label: title, weight: Weight::Primary, disabled: busy() }
                Button { label: other, weight: Weight::Link, onclick: move |()| change(other_way) }
            }
        }
    }
}
