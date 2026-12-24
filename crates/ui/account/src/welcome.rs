/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 17:08:46.569059
+ Revised: 	2026/12/24 17:23:26.523048
*/

//! The first screen without a sign-in: sign in, or make an account.

use dioxus::prelude::*;
use selkar_accounts::{Account, Failure};
use selkar_backend_client::Backend;
use selkar_ui_shared::{Button, Field, FieldKind, Problem, SignedIn, Weight, use_signed_in, use_strings};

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

/// Signing in, or making an account, with `children` under it.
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
    rsx! {
        main { class: "middle",
            header {
                h1 { "Selkar" }
                p { class: "tagline", {texts.tagline} }
            }
            form { class: "card", onsubmit: submit,
                h2 { {title} }
                if is_new {
                    Field { label: texts.display_name, kind: FieldKind::Name, value: form.display_name }
                }
                Field { label: texts.email, kind: FieldKind::Email, value: form.email }
                Field { key: "{is_new}", label: texts.password, kind: password, value: form.password, hint }
                Problem { failure: failure() }
                Button { label: title, weight: Weight::Primary, disabled: busy() }
                Button { label: other, weight: Weight::Link, onclick: move |()| change(other_way) }
            }
            {children}
        }
    }
}
