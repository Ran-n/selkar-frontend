//! Where this build's server is.

#[cfg(not(target_arch = "wasm32"))]
const LOCAL_SERVER: &str = "http://127.0.0.1:8000";

/// `SELKAR_API_URL` as it was when the app was built, else the server on this computer.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn of_this_build() -> String {
    option_env!("SELKAR_API_URL").unwrap_or(LOCAL_SERVER).to_owned()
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
