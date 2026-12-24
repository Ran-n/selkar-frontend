/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 17:08:46.418105
+ Revised: 	2026/12/24 17:23:26.360559
*/

//! Where this build's server is.

#[cfg(not(target_arch = "wasm32"))]
const LOCAL_SERVER: &str = "http://127.0.0.1:8000";
#[cfg(not(target_arch = "wasm32"))]
const PUBLIC_SERVER: &str = "https://api.selkar.breren.com";

/// `SELKAR_API_URL` as it was when the app was built, else the public server for a release and the one on this computer
/// for a debug build.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn of_this_build() -> String {
    let usual = if cfg!(debug_assertions) {
        LOCAL_SERVER
    } else {
        PUBLIC_SERVER
    };
    option_env!("SELKAR_API_URL").unwrap_or(usual).to_owned()
}

/// The page's own origin: the site passes `/api` on to the server, so the sign-in cookie can be `SameSite=Strict` and no
/// cross-origin rule is needed.
#[cfg(target_arch = "wasm32")]
pub(crate) fn of_this_build() -> String {
    let origin = web_sys::window().and_then(|window| window.location().origin().ok());
    origin.unwrap_or_else(|| {
        tracing::error!(target: crate::LOG, "the page has no origin");
        String::new()
    })
}
