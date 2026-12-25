/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:46:33.766558
+ Revised: 	2026/12/25 17:58:49.885557
*/

//! Notices outside the app: this computer's notifications for what is new, and the phone's place on the server.

use selkar_backend_client::Backend;
use selkar_i18n::Strings;
use selkar_notifications::{Notification, NotificationKind};
use serde_json::json;

const LOG: &str = "selkar::notices";
/// The most notifications shown at once.
const MOST: usize = 5;

/// What was done so far.
pub(crate) struct Outside {
    backend: Backend,
    texts: &'static Strings,
    /// The newest entry known, once the list has been read; what is there the first time isn't news.
    newest: Option<i64>,
    /// The token the server has.
    token: Option<String>,
}

/// What an entry says.
pub(crate) fn said(texts: &Strings, entry: &Notification) -> String {
    let preorder = entry.preorder.as_ref().and_then(|preorder| preorder.whole());
    let title = preorder.map(|preorder| preorder.title.as_str()).unwrap_or_default();
    let units = entry.quantity.map(|quantity| quantity.to_string()).unwrap_or_default();
    texts.notices.said(entry.kind, (title, &units))
}

impl Outside {
    pub(crate) fn start(backend: Backend, texts: &'static Strings, account: i64) -> Self {
        let kinds = NotificationKind::ALL.map(|kind| (kind.as_str(), texts.notices.said(kind, ("{0}", "{1}"))));
        let mut words: serde_json::Map<_, _> = kinds
            .into_iter()
            .map(|(name, text)| (name.into(), json!(text)))
            .collect();
        words.insert("other".into(), json!(texts.notices.other));
        words.insert("notices".into(), json!(texts.notices.notices));
        selkar_notices::start(&json!(words).to_string(), account);
        Self {
            backend,
            texts,
            newest: None,
            token: None,
        }
    }

    /// Whether Firebase still owes this phone's token, or the server doesn't have it.
    pub(crate) fn is_waiting(&self) -> bool {
        selkar_notices::PUSHES && self.token.is_none()
    }

    /// Gives the server this phone's token, when there is a new one.
    pub(crate) async fn register(&mut self) {
        let token = selkar_notices::token();
        if token.is_none() || token == self.token {
            return;
        }
        let sent = self.backend.set_push_device(token.as_deref().unwrap_or_default());
        match sent.await {
            Ok(()) => self.token = token,
            Err(reason) => tracing::warn!(target: LOG, ?reason, "the server doesn't have this phone yet"),
        }
    }

    /// Shows what is new since the last time, on computers. By number, because the unread count stays the same when one
    /// entry is read and another comes.
    pub(crate) async fn show_new(&mut self) {
        if !selkar_notices::SHOWS {
            return;
        }
        let Ok(entries) = self.backend.notifications(MOST).await else {
            return;
        };
        let last = entries.first().map_or(0, |entry| entry.id);
        let Some(known) = self.newest.replace(last) else { return };
        let new: Vec<_> = entries
            .iter()
            .filter(|entry| entry.id > known && entry.read_at.is_none())
            .collect();
        if new.is_empty() {
            return;
        }
        let muted = self.backend.push_opt_outs().await.unwrap_or_default();
        for entry in new.iter().rev().filter(|entry| !muted.contains(&entry.kind)) {
            selkar_notices::show(&said(self.texts, entry));
        }
    }
}
