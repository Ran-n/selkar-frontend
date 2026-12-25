/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:08:13.377465
+ Revised: 	2026/12/25 16:08:13.377465
*/

//! Windows Credential Manager, the macOS Keychain or the Linux Secret Service.

use keyring::{Entry, Error};
use selkar_accounts::{StoreFailure, TokenStore};

const SERVICE: &str = "Selkar";
const ENTRY: &str = "session";

pub(crate) struct Keyring;

impl TokenStore for Keyring {
    fn read(&self) -> Result<Option<String>, StoreFailure> {
        match entry()?.get_password() {
            Ok(token) => Ok(Some(token)),
            Err(Error::NoEntry) => Ok(None),
            Err(error) => Err(failed(error)),
        }
    }

    fn write(&self, token: &str) -> Result<(), StoreFailure> {
        entry()?.set_password(token).map_err(failed)
    }

    fn forget(&self) -> Result<(), StoreFailure> {
        match entry()?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(error) => Err(failed(error)),
        }
    }
}

fn entry() -> Result<Entry, StoreFailure> {
    Entry::new(SERVICE, ENTRY).map_err(failed)
}

fn failed(error: Error) -> StoreFailure {
    StoreFailure(error.to_string())
}
