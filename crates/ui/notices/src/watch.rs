/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:46:33.878986
+ Revised: 	2026/12/24 16:57:32.821852
*/

//! Looking for news while the app is open. The page's own clock does the waiting on every platform, so a phone with the
//! app in the background looks for nothing; coming back to the app looks at once.

use std::time::Duration;

use dioxus::prelude::*;
use selkar_accounts::Failure;
use selkar_backend_client::Backend;
use selkar_notifications::{Leads, next_look};
use selkar_ui_shared::{use_account, use_failure, use_lang};

use crate::outside::Outside;

const LOG: &str = "selkar::notices";
/// On a new phone Firebase takes a moment to give the token, and the person may leave right after signing up.
const TOKEN_WAIT: Duration = Duration::from_secs(1);
const TOKEN_TRIES: u32 = 30;

/// An entry to open: its number, where it leads and its preorder.
pub type Opened = (i64, Leads, Option<i64>);

/// How many entries are unread, and how to say that some were read.
#[derive(Clone, Copy, PartialEq)]
pub struct Watch {
    /// The unread entries.
    pub unread: Signal<i64>,
    /// Looks now.
    pub look: Callback<()>,
    /// Marks an entry read. It goes on when the list is left.
    pub read: Callback<i64>,
}

/// The unread entries, with the ways to change them.
fn use_unread(backend: Backend) -> Watch {
    let mut unread = use_signal(|| 0);
    let asked = backend.clone();
    let look = use_callback(move |()| {
        let backend = asked.clone();
        spawn(async move {
            if let Ok(count) = backend.unread().await {
                unread.set(count);
            }
        });
    });
    let read = use_callback(move |id| {
        let backend = backend.clone();
        spawn(async move {
            if let Err(reason) = backend.mark_read(id).await {
                tracing::warn!(target: LOG, ?reason, "an entry stays unread");
            }
            look.call(());
        });
    });
    Watch { unread, look, read }
}

/// Looks for news until the account signs out. `onopen` gets the push that was pressed.
pub fn use_watch(onopen: Callback<Opened>) -> Watch {
    let backend = use_context::<Backend>();
    let watch = use_unread(backend.clone());
    let (_, note) = use_failure();
    let lang = use_lang();
    let account = use_account().map(|account| account.id).unwrap_or_default();
    use_future(move || {
        let backend = backend.clone();
        async move {
            let mut outside = Outside::start(backend.clone(), lang.strings(), account);
            let (mut quiet, mut tries) = (0, 0);
            loop {
                if let Some(tapped) = selkar_notices::tapped() {
                    watch.read.call(tapped.notification);
                    onopen.call((tapped.notification, tapped.kind.leads(), tapped.preorder));
                }
                match look(&backend, watch.unread).await {
                    Ok(true) => quiet = 0,
                    Ok(false) => quiet += 1,
                    Err(Failure::SignedOut) => return note.call(Some(Failure::SignedOut)),
                    Err(_) => quiet += 1,
                }
                outside.show_new().await;
                outside.register().await;
                while outside.is_waiting() && tries < TOKEN_TRIES && wait(TOKEN_WAIT).await {
                    tries += 1;
                    outside.register().await;
                }
                if !wait(next_look(quiet)).await {
                    return;
                }
            }
        }
    });
    watch
}

/// Whether the number of unread entries changed.
async fn look(backend: &Backend, mut unread: Signal<i64>) -> Result<bool, Failure> {
    let count = backend.unread().await?;
    let is_new = count != *unread.peek();
    if is_new {
        unread.set(count);
    }
    Ok(is_new)
}

/// Waits that long, or until the app is on the screen again. `false` where there is no page to wait in.
async fn wait(time: Duration) -> bool {
    let time = time.as_millis();
    let script = format!(
        "await new Promise((done) => {{
            const end = () => {{ clearTimeout(clock); document.removeEventListener('visibilitychange', back); done(); }};
            const back = () => {{ if (!document.hidden) end(); }};
            const clock = setTimeout(end, {time});
            document.addEventListener('visibilitychange', back);
        }});
        return true;"
    );
    document::eval(&script).join::<bool>().await.unwrap_or(false)
}
