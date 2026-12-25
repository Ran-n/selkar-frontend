/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:35.115113
+ Revised: 	2026/12/25 16:18:55.646841
*/

//! The shell: provides the language, the server and the sign-in to every screen, and places them.

use dioxus::prelude::*;
use selkar_accounts::Failure;
use selkar_backend_client::Backend;
use selkar_connection::Connection;
use selkar_credentials::token_store;
use selkar_device::Choices;
use selkar_i18n::Strings;
use selkar_notifications::Leads;
use selkar_ui_account::{AccountScreen, Welcome};
use selkar_ui_admin::AdminScreen;
use selkar_ui_buying::{Browse, Mine, PreorderPage};
use selkar_ui_home::Home;
use selkar_ui_notices::{Bell, Notices, Opened, use_watch};
use selkar_ui_selling::ShopScreen;
use selkar_ui_settings::{FoldedSettings, Settings};
use selkar_ui_shared::{
    Kept, SignedIn, THEME, colours_of, use_account, use_bars, use_device_choices, use_keep, use_memory, use_remembered,
    use_strings,
};
use selkar_ui_updates::{News, use_updates};

/// The whole app.
#[component]
pub fn Shell() -> Element {
    let backend = use_hook(|| Backend::for_this_build(token_store()));
    let device = use_hook(Choices::read);
    rsx! { ShellWith { backend, device } }
}

/// What [`ShellWith`] is given. Two are never told apart, because the app has one server.
#[derive(Clone, Props)]
pub struct ShellProps {
    /// The server.
    backend: Backend,
    /// The remembered choices, instead of the ones kept on this device.
    #[props(default)]
    kept: Option<Kept>,
    /// What is chosen for this device.
    #[props(default)]
    device: Choices,
}

impl PartialEq for ShellProps {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// Names the page as the app. In a window of its own `document::Title` names only the window, and a screen reader would
/// read the framework's name for the page.
fn use_page_name() {
    use_effect(|| {
        document::eval("document.title = 'Selkar';");
    });
}

/// The app on `backend`, so tests can bring their own.
#[expect(
    non_snake_case,
    reason = "a component, whose properties are written by hand for their comparison"
)]
pub fn ShellWith(props: ShellProps) -> Element {
    let device = use_device_choices(props.device);
    use_page_name();
    use_updates();
    let backend = use_context_provider(|| props.backend);
    let mut signed_in = use_context_provider(|| Signal::new(SignedIn::Unknown));
    use_bars(move || !matches!(*signed_in.read(), SignedIn::As(_)));
    let memory = use_memory(props.kept);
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
    use_effect(move || {
        if matches!(*signed_in.read(), SignedIn::Nobody(_)) {
            selkar_notices::stop();
        }
    });
    rsx! {
        document::Title { "Selkar" }
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1, viewport-fit=cover" }
        style { {THEME} }
        style { {colours_of(device.choices().theme)} }
        div { lang: device.lang().code(),
            match signed_in() {
                SignedIn::Unknown => rsx! { Home { state: connection(), onretry: resume } },
                SignedIn::Nobody(_) => rsx! { Welcome { FoldedSettings {} } },
                SignedIn::As(_) if memory.is_ready() => rsx! { Rooms {} },
                SignedIn::As(_) => rsx! {},
            }
            News {}
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Room {
    Preorders,
    SignUps,
    Shop,
    Account,
    Admin,
    Notices,
}

impl Room {
    const ALL: [Self; 6] = [
        Self::Preorders,
        Self::SignUps,
        Self::Shop,
        Self::Account,
        Self::Admin,
        Self::Notices,
    ];

    /// Its name among the remembered choices.
    fn as_str(self) -> &'static str {
        match self {
            Self::Preorders => "preorders",
            Self::SignUps => "sign_ups",
            Self::Shop => "shop",
            Self::Account => "account",
            Self::Admin => "admin",
            Self::Notices => "notices",
        }
    }

    fn label(self, texts: &Strings) -> &'static str {
        match self {
            Self::Preorders => texts.preorders.preorders,
            Self::SignUps => texts.preorders.sign_ups,
            Self::Shop => texts.selling.shop,
            Self::Account => texts.account,
            Self::Admin => texts.admin,
            Self::Notices => texts.notices.notices,
        }
    }
}

/// The screens of someone signed in, and the way between them. The one they are on is remembered; a preorder opened from
/// a list stays over it until they go back or elsewhere.
#[component]
fn Rooms() -> Element {
    let texts = use_strings();
    let mut kept = use_remembered("room", "preorders");
    let mut opened = use_signal(|| None::<i64>);
    let is_admin = use_account().is_some_and(|account| account.is_admin);
    let rooms = Room::ALL
        .into_iter()
        .filter(move |room| is_admin || *room != Room::Admin);
    let shown = rooms
        .clone()
        .find(|room| room.as_str() == *kept.read())
        .unwrap_or(Room::Preorders);
    let open = move |id: i64| opened.set(Some(id));
    let mut go = move |room: Room| {
        opened.set(None);
        kept.set(room.as_str().to_owned());
    };
    // a list of one: opening a notice makes the screen again, even the one already shown, so it asks the server
    let mut visit = use_signal(|| 0);
    let keep = use_keep();
    let follow = use_callback(move |(_, leads, preorder): Opened| {
        visit += 1;
        match leads {
            Leads::SignUp => {
                go(Room::SignUps);
                opened.set(preorder);
            }
            Leads::OwnPreorder | Leads::Shop => {
                let open = preorder.map(|id| id.to_string()).unwrap_or_default();
                keep.call(("selling.open", "", open));
                go(Room::Shop);
            }
            Leads::Admin => go(Room::Admin),
            Leads::Nowhere => {}
        }
    });
    let watch = use_watch(follow);
    let open_entry = move |entry: Opened| {
        watch.read.call(entry.0);
        follow.call(entry);
    };
    rsx! {
        nav {
            for room in rooms.filter(|room| *room != Room::Notices) {
                button {
                    key: "{room.as_str()}",
                    r#type: "button",
                    aria_current: if shown == room { "page" },
                    onclick: move |_| go(room),
                    {room.label(texts)}
                }
            }
            Bell { unread: (watch.unread)(), is_current: shown == Room::Notices, onopen: move |()| go(Room::Notices) }
        }
        for visit in [visit()] {
            div { key: "{visit}",
                match (shown, opened()) {
                    (Room::Preorders | Room::SignUps, Some(id)) => rsx! {
                        PreorderPage { id, onback: move |()| opened.set(None) }
                    },
                    (Room::Preorders, None) => rsx! { Browse { onopen: open } },
                    (Room::SignUps, None) => rsx! { Mine { onopen: open } },
                    (Room::Shop, _) => rsx! { ShopScreen {} },
                    (Room::Account, _) => rsx! { AccountScreen { Settings {} } },
                    (Room::Admin, _) => rsx! { AdminScreen {} },
                    (Room::Notices, _) => rsx! { Notices { watch, onopen: open_entry } },
                }
            }
        }
    }
}
