/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:08:13.306062
+ Revised: 	2026/12/25 16:08:13.306062
*/

//! The Android Keystore, through the activity (packaging/android/MainActivity.kt).

use jni::objects::{JString, JValue};
use selkar_accounts::{StoreFailure, TokenStore};
use selkar_android::{JniError, with_activity};

pub(crate) struct Keystore;

impl TokenStore for Keystore {
    fn read(&self) -> Result<Option<String>, StoreFailure> {
        let read = with_activity(|env, activity| {
            let token = env
                .call_method(activity, "readToken", "()Ljava/lang/String;", &[])?
                .l()?;
            if token.is_null() {
                return Ok(None);
            }
            Ok(Some(env.get_string(&JString::from(token))?.into()))
        });
        read.map_err(failed)
    }

    fn write(&self, token: &str) -> Result<(), StoreFailure> {
        let written = with_activity(|env, activity| {
            let token = env.new_string(token)?;
            env.call_method(
                activity,
                "writeToken",
                "(Ljava/lang/String;)V",
                &[JValue::Object(&token)],
            )?;
            Ok(())
        });
        written.map_err(failed)
    }

    fn forget(&self) -> Result<(), StoreFailure> {
        let forgotten = with_activity(|env, activity| {
            env.call_method(activity, "forgetToken", "()V", &[])?;
            Ok(())
        });
        forgotten.map_err(failed)
    }
}

fn failed(error: JniError) -> StoreFailure {
    StoreFailure(error.to_string())
}
