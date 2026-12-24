//! The shell: provides the language, the server and the sign-in to every screen, and places them.

use dioxus::prelude::*;
use selkar_accounts::Failure;
use selkar_backend_client::Backend;
use selkar_connection::Connection;
use selkar_credentials::token_store;
use selkar_locale::device_language;
use selkar_ui_account::{AccountScreen, Welcome};
use selkar_ui_admin::AdminScreen;
use selkar_ui_home::Home;
use selkar_ui_shared::{SignedIn, THEME, use_account, use_strings};

/// The whole app.
#[component]
pub fn Shell() -> Element {
    let backend = use_hook(|| Backend::for_this_build(token_store()));
    rsx! { ShellWith { backend } }
}

/// What [`ShellWith`] is given. Two are never told apart, because the app has one server.
#[derive(Clone, Props)]
pub struct ShellProps {
    /// The server.
    backend: Backend,
}

impl PartialEq for ShellProps {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// The app on `backend`, so tests can bring their own.
#[expect(
    non_snake_case,
    reason = "a component, whose properties are written by hand for their comparison"
)]
pub fn ShellWith(props: ShellProps) -> Element {
    let lang = use_context_provider(|| Signal::new(device_language()));
    let backend = use_context_provider(|| props.backend);
    let mut signed_in = use_context_provider(|| Signal::new(SignedIn::Unknown));
    let mut connection = use_signal(Connection::default);
    let resume = use_callback(move |()| {
        let backend = backend.clone();
        connection.set(Connection::Checking);
        spawn(async move {
            match backend.resume().await {
                Ok(Some(account)) => signed_in.set(SignedIn::As(account)),
                Ok(None) | Err(Failure::SignedOut) => signed_in.set(SignedIn::Nobody(false)),
                Err(_) => connection.set(Connection::Unreachable),
            }
        });
    });
    use_hook(move || resume.call(()));
    rsx! {
        document::Title { "Selkar" }
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1, viewport-fit=cover" }
        style { {THEME} }
        div { lang: lang.read().code(),
            match signed_in() {
                SignedIn::Unknown => rsx! { Home { state: connection(), onretry: resume } },
                SignedIn::Nobody(_) => rsx! { Welcome {} },
                SignedIn::As(_) => rsx! { Rooms {} },
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Room {
    Account,
    Admin,
}

/// The screens of someone signed in. Only admins have more than one so far, so only they see the way between them.
#[component]
fn Rooms() -> Element {
    let texts = use_strings();
    let mut room = use_signal(|| Room::Account);
    let is_admin = use_account().is_some_and(|account| account.is_admin);
    let shown = if is_admin { room() } else { Room::Account };
    rsx! {
        if is_admin {
            nav {
                for (to, label) in [(Room::Account, texts.account), (Room::Admin, texts.admin)] {
                    button {
                        key: "{label}",
                        r#type: "button",
                        aria_current: if shown == to { "page" },
                        onclick: move |_| room.set(to),
                        {label}
                    }
                }
            }
        }
        match shown {
            Room::Account => rsx! { AccountScreen {} },
            Room::Admin => rsx! { AdminScreen {} },
        }
    }
}
