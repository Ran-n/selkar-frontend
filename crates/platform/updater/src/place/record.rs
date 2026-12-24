/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:35:19.986488
+ Revised: 	2026/12/24 20:53:18.651334
*/

//! The installed-app record in the registry, as the updater reads and writes it.

use std::path::PathBuf;

use crate::{InstallRecord, RecordValues, UNINSTALL_KEY};
use selkar_desktop::{RecordFields, UninstallEntry};

/// The installer's uninstall entry for this user, or for all users.
pub struct WindowsRecord(UninstallEntry);

impl WindowsRecord {
    /// This user's entry, or in a debug build the `SELKAR_UPDATE_RECORD` override's.
    pub fn per_user() -> Self {
        let key = crate::overrides::value(crate::overrides::RECORD_VAR);
        Self(UninstallEntry::new(key.as_deref().unwrap_or(UNINSTALL_KEY)))
    }

    /// The entry of an all-users install.
    pub fn all_users() -> Self {
        Self(UninstallEntry::all_users(UNINSTALL_KEY))
    }
}

impl InstallRecord for WindowsRecord {
    fn installed_folder(&self) -> Result<Option<PathBuf>, String> {
        self.0.install_location().map_err(|error| error.to_string())
    }

    fn version(&self) -> Result<Option<String>, String> {
        self.0.display_version().map_err(|error| error.to_string())
    }

    fn write(&self, values: &RecordValues) -> Result<(), String> {
        let fields = RecordFields {
            display_name: &values.display_name,
            version: &values.display_version,
            major: values.major,
            minor: values.minor,
        };
        self.0.write(&fields).map_err(|error| error.to_string())
    }
}
