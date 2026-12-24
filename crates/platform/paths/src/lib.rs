/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:42.130884
+ Revised: 	2026/12/24 18:12:31.683034
*/

//! Where the app keeps its files.
//!
//! - Windows: `%APPDATA%\Breren\selkar\data`, Breren being the publisher.
//! - Android: the app's private files folder + `data`.
//! - Elsewhere: `$XDG_DATA_HOME/selkar`, or `~/.local/share/selkar`.
//!
//! `SELKAR_DATA_DIR` overrides all of them (tests, a portable copy). The web keeps no files.

use std::path::PathBuf;

/// The variable that overrides the folder.
pub const OVERRIDE_ENV: &str = "SELKAR_DATA_DIR";

/// No folder could be worked out.
#[derive(Debug, thiserror::Error)]
pub enum PathError {
    /// The system names no home for application data.
    #[error("the system names no folder for application data")]
    NoHome,
    /// Android did not answer.
    #[error("Android gave no files folder: {0}")]
    Android(String),
}

/// The folder the app's data lives in. It may not exist yet.
///
/// # Errors
/// [`PathError`] when the system names none.
pub fn data_dir() -> Result<PathBuf, PathError> {
    match std::env::var_os(OVERRIDE_ENV) {
        Some(dir) if !dir.is_empty() => Ok(dir.into()),
        _ => system_dir(),
    }
}

#[cfg(windows)]
fn system_dir() -> Result<PathBuf, PathError> {
    let roaming = std::env::var_os("APPDATA").ok_or(PathError::NoHome)?;
    Ok(PathBuf::from(roaming).join("Breren").join("selkar").join("data"))
}

#[cfg(target_os = "android")]
fn system_dir() -> Result<PathBuf, PathError> {
    use jni::objects::JString;
    selkar_android::with_activity(|env, activity| {
        let dir = env.call_method(activity, "getFilesDir", "()Ljava/io/File;", &[])?.l()?;
        let path = env
            .call_method(&dir, "getAbsolutePath", "()Ljava/lang/String;", &[])?
            .l()?;
        let path: String = env.get_string(&JString::from(path))?.into();
        Ok(PathBuf::from(path).join("data"))
    })
    .map_err(|e| PathError::Android(e.to_string()))
}

#[cfg(not(any(windows, target_os = "android")))]
fn system_dir() -> Result<PathBuf, PathError> {
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME") {
        return Ok(PathBuf::from(dir).join("selkar"));
    }
    let home = std::env::var_os("HOME").ok_or(PathError::NoHome)?;
    Ok(PathBuf::from(home).join(".local/share/selkar"))
}
