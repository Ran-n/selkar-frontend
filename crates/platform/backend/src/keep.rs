/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:08:12.602371
+ Revised: 	2026/12/25 16:08:12.602371
*/

//! The sign-in token: in memory for the requests, and in the system's store for the next run. A store that fails is
//! logged and the app goes on; the person signs in again next time.

use std::sync::{Arc, PoisonError, RwLock};

use selkar_accounts::{StoreFailure, TokenStore};

use crate::LOG;

#[derive(Clone)]
pub(crate) struct Keep {
    token: Arc<RwLock<Option<String>>>,
    store: Option<Arc<dyn TokenStore>>,
}

impl Keep {
    pub(crate) fn new(store: Option<Arc<dyn TokenStore>>) -> Self {
        Self {
            token: Arc::default(),
            store,
        }
    }

    /// Whether the browser keeps the sign-in instead, in a cookie.
    pub(crate) fn in_cookie(&self) -> bool {
        self.store.is_none()
    }

    pub(crate) fn token(&self) -> Option<String> {
        self.token.read().unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn set(&self, token: Option<String>) {
        *self.token.write().unwrap_or_else(PoisonError::into_inner) = token;
    }

    /// Takes the token of the last run from the store.
    pub(crate) async fn load(&self) {
        if let Some(token) = self.with_store("read", |store| store.read()).await.flatten() {
            self.set(Some(token));
        }
    }

    pub(crate) async fn save(&self, token: String) {
        self.set(Some(token.clone()));
        self.with_store("write", move |store| store.write(&token)).await;
    }

    pub(crate) async fn forget(&self) {
        self.set(None);
        self.with_store("forget", |store| store.forget()).await;
    }

    /// Runs `work` on the store away from the screen's thread, because a system store can take its time.
    async fn with_store<T: Send + 'static>(
        &self,
        what: &'static str,
        work: impl FnOnce(&dyn TokenStore) -> Result<T, StoreFailure> + Send + 'static,
    ) -> Option<T> {
        let store = self.store.clone()?;
        let done = off_thread(move || work(store.as_ref())).await;
        done.inspect_err(|error| tracing::error!(target: LOG, %error, what, "the token store failed"))
            .ok()
    }
}

#[cfg(not(target_arch = "wasm32"))]
async fn off_thread<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, StoreFailure> + Send + 'static,
) -> Result<T, StoreFailure> {
    tokio::task::spawn_blocking(work)
        .await
        .unwrap_or_else(|error| Err(StoreFailure(error.to_string())))
}

/// The web has one thread, and no store.
#[cfg(target_arch = "wasm32")]
async fn off_thread<T>(work: impl FnOnce() -> Result<T, StoreFailure>) -> Result<T, StoreFailure> {
    work()
}
