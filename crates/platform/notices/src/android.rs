/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:46:32.699378
+ Revised: 	2026/12/25 02:56:05.385496
*/

//! Pushes on Android, through the activity (packaging/android/MainActivity.kt).

use jni::objects::{JString, JValue};
use selkar_android::{JniError, with_activity};

use crate::Tapped;

const LOG: &str = "selkar::notices";
/// The Firebase project this build is for; empty without one (build.rs).
const FIREBASE: &str = env!("SELKAR_FIREBASE");

/// Whether [`show`] does something here.
pub const SHOWS: bool = false;

/// Whether this build gets pushes, so a token will come.
pub const PUSHES: bool = !FIREBASE.is_empty();

/// Hands over the words for each kind, because pushes are shown while this side isn't running, and the account that is
/// signed in.
pub fn start(words: &str, account: i64) {
    let started = with_activity(|env, activity| {
        let (firebase, words) = (env.new_string(FIREBASE)?, env.new_string(words)?);
        let account = env.new_string(account.to_string())?;
        let given = [
            JValue::Object(&firebase),
            JValue::Object(&words),
            JValue::Object(&account),
        ];
        let types = "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V";
        env.call_method(activity, "startPushes", types, &given)?;
        Ok(())
    });
    log(started, "pushes can't start");
}

/// Takes away what the last account was told, and shows nothing more until the next one signs in.
pub fn stop() {
    let stopped = with_activity(|env, activity| {
        env.call_method(activity, "stopPushes", "()V", &[])?;
        Ok(())
    });
    log(stopped, "the last account's notifications stay");
}

/// Asks once whether the app may notify; never in a build without pushes, which has nothing to show.
pub fn ask() {
    if !PUSHES {
        return;
    }
    let asked = with_activity(|env, activity| {
        env.call_method(activity, "askToNotify", "()V", &[])?;
        Ok(())
    });
    log(asked, "couldn't ask to notify");
}

/// Shows nothing: pushes come here by themselves.
pub fn show(_text: &str) {}

/// The phone's token, once Firebase has given one.
#[must_use]
pub fn token() -> Option<String> {
    text("pushToken")
}

/// The push that was pressed since the last question.
#[must_use]
pub fn tapped() -> Option<Tapped> {
    text("takeTapped").as_deref().and_then(Tapped::read)
}

/// What a method without arguments answers.
fn text(method: &str) -> Option<String> {
    let answer = with_activity(|env, activity| {
        let answer = env.call_method(activity, method, "()Ljava/lang/String;", &[])?.l()?;
        if answer.is_null() {
            return Ok(None);
        }
        Ok(Some(env.get_string(&JString::from(answer))?.into()))
    });
    log(answer, "the activity didn't answer").flatten()
}

fn log<T>(done: Result<T, JniError>, what: &str) -> Option<T> {
    done.inspect_err(|error| tracing::warn!(target: LOG, %error, "{what}"))
        .ok()
}
