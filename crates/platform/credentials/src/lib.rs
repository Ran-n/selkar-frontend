/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:08:13.518115
+ Revised: 	2026/12/25 16:08:13.518115
*/

//! The sign-in token, kept where the system protects it: the credential store on computers, the Keystore on Android. On
//! the web it is a cookie the server sets, which the page can't read, so there is nothing to keep here.

use std::sync::Arc;

use selkar_accounts::TokenStore;

#[cfg(target_os = "android")]
mod android;
#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
mod computer;

/// This system's store; `None` on the web, where the browser keeps the cookie.
#[must_use]
pub fn token_store() -> Option<Arc<dyn TokenStore>> {
    #[cfg(target_os = "android")]
    return Some(Arc::new(android::Keystore));
    #[cfg(target_arch = "wasm32")]
    return None;
    #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
    return Some(Arc::new(computer::Keyring));
}
