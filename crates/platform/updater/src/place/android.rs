/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:28.752199
+ Revised: 	2026/12/24 17:23:34.853414
*/

//! Android: the verified APK goes to the system's package installer (`MainActivity.installApk`), Android's way for an
//! app to update itself. Android asks the person, refuses an APK signed with another key or of an older version, and
//! starts the new version itself.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use jni::objects::{JString, JValue};
use selkar_android::{JniError, with_activity};

use crate::{InstallError, Replacer, Staged};

/// What `MainActivity.kt` answers when Android wants the person's permission first.
const ALLOW: &str = "allow";
/// Its answer when the person declined the update.
const CANCELLED: &str = "cancelled";
/// How often Android's answer is looked for.
const ANSWER_POLL: Duration = Duration::from_millis(500);
/// A person who hasn't answered by then has left Android's question open; nothing more is told.
const ANSWER_LIMIT: Duration = Duration::from_mins(30);

/// Android's last word on the update it was handed: empty when it is installed, `None` while the person decides.
fn answer() -> Result<Option<String>, InstallError> {
    with_activity(|env, activity| {
        let answer = env
            .call_method(activity, "installAnswer", "()Ljava/lang/String;", &[])?
            .l()?;
        if answer.is_null() {
            return Ok(None);
        }
        let answer: String = env.get_string(&JString::from(answer))?.into();
        Ok::<_, JniError>(Some(answer))
    })
    .map_err(|e| InstallError::Replace(e.to_string()))
}

/// The app's cache folder.
pub(super) fn cache_dir() -> Result<PathBuf, String> {
    with_activity(|env, activity| {
        let dir = env.call_method(activity, "getCacheDir", "()Ljava/io/File;", &[])?.l()?;
        let path = env
            .call_method(&dir, "getAbsolutePath", "()Ljava/lang/String;", &[])?
            .l()?;
        let path: String = env.get_string(&JString::from(path))?.into();
        Ok::<_, JniError>(PathBuf::from(path))
    })
    .map_err(|e| e.to_string())
}

/// Hands the download to Android's installer, which copies it before this returns.
pub(super) struct HandOver;

impl Replacer for HandOver {
    /// Android's permission to install apps, asked for before a download that would be lost without it.
    fn ready(&self) -> Result<(), InstallError> {
        let allowed = with_activity(|env, activity| Ok(env.call_method(activity, "mayInstall", "()Z", &[])?.z()?));
        match allowed {
            Ok(true) => Ok(()),
            Ok(false) => Err(InstallError::Replace(ALLOW.to_owned())),
            Err(error) => Err(InstallError::Replace(error.to_string())),
        }
    }

    fn outcome(&self) -> Result<(), InstallError> {
        let until = Instant::now() + ANSWER_LIMIT;
        while Instant::now() < until {
            match answer()?.as_deref() {
                None => std::thread::sleep(ANSWER_POLL),
                Some("") => return Ok(()),
                Some(CANCELLED) => return Err(InstallError::Cancelled),
                Some(why) => return Err(InstallError::Replace(why.to_owned())),
            }
        }
        Ok(())
    }

    fn replace(&self, file: &dyn Staged) -> Result<(), InstallError> {
        let refusal = with_activity(|env, activity| {
            let path = env.new_string(file.path().display().to_string())?;
            let (name, takes) = ("installApk", "(Ljava/lang/String;)Ljava/lang/String;");
            let answer = env.call_method(activity, name, takes, &[JValue::Object(&path)])?.l()?;
            if answer.is_null() {
                return Ok(None);
            }
            let refusal: String = env.get_string(&JString::from(answer))?.into();
            Ok::<_, JniError>(Some(refusal))
        })
        .map_err(|e| InstallError::Replace(e.to_string()))?;
        refusal.map_or(Ok(()), |why| Err(InstallError::Replace(why)))
    }
}
