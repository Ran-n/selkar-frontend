/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 17:08:54.475005
+ Revised: 	2026/12/24 18:12:32.396397
*/

//! What leaves the app: a page in the browser, and a text file the person asked to see.

use dioxus::prelude::*;

/// Opens `url` in the browser.
pub fn open_page(url: &str) {
    let url = serde_json::Value::from(url);
    document::eval(&format!(
        "const link = document.body.appendChild(document.createElement('a'));
         link.href = {url}; link.target = '_blank'; link.rel = 'noopener'; link.click(); link.remove();"
    ));
}

/// Shows `text` as the file `name`: a computer opens it in its text editor, a phone saves it in Downloads (Android 9 in the
/// app's own folder) and a browser
/// downloads it. Answers where it went, or `None` when it couldn't.
pub async fn show_file(name: &'static str, text: &'static str) -> Option<String> {
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    return open_text(name, text);
    #[cfg(any(target_arch = "wasm32", target_os = "android"))]
    return save(name, text).await;
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn open_text(name: &str, text: &str) -> Option<String> {
    let path = selkar_paths::data_dir()
        .inspect_err(|error| tracing::error!(target: "selkar::files", %error, "no folder for the file"))
        .ok()?
        .join(name);
    let folder = path.parent().map_or(Ok(()), std::fs::create_dir_all);
    folder
        .and_then(|()| std::fs::write(&path, text))
        .inspect_err(|error| tracing::error!(target: "selkar::files", %error, "the file could not be saved"))
        .ok()?;
    selkar_desktop::open(&path);
    Some(path.display().to_string())
}

/// On Android `MainActivity.kt` writes the file.
#[cfg(any(target_arch = "wasm32", target_os = "android"))]
async fn save(name: &str, text: &str) -> Option<String> {
    let (file, body) = (serde_json::Value::from(name), serde_json::Value::from(text));
    let saved = document::eval(&format!(
        "const name = {file}, text = {body};
         if (window.SelkarFiles) return window.SelkarFiles.save(name, text);
         const link = document.createElement('a');
         link.href = URL.createObjectURL(new Blob([text], {{type: 'text/plain'}}));
         link.download = name; link.click();
         setTimeout(() => URL.revokeObjectURL(link.href), 60000);
         return name;"
    ))
    .join::<Option<String>>()
    .await;
    saved
        .inspect_err(|error| tracing::error!(target: "selkar::files", %error, "the file could not be saved"))
        .ok()?
}
