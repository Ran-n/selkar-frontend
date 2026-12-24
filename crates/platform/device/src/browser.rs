/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 17:08:49.995075
+ Revised: 	2026/12/24 17:23:31.128418
*/

//! The browser's storage for this site.

const ENTRY: &str = "selkar.device";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub(crate) fn read() -> Option<String> {
    storage()?.get_item(ENTRY).ok()?
}

pub(crate) fn write(text: &str) -> Result<(), &'static str> {
    let storage = storage().ok_or("this browser keeps nothing for the site")?;
    storage.set_item(ENTRY, text).map_err(|_| "the site's storage is full")
}
