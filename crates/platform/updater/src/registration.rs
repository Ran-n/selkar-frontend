/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:25.711861
+ Revised: 	2026/12/25 00:19:33.197083
*/

//! Keeping the system's installed-app record at the running version after an in-app update,
//! which swaps only the program. A portable copy elsewhere never touches the record.

use std::path::{Path, PathBuf};

use semver::Version;

use crate::target::APP_DISPLAY;

/// The installer's application id; it never changes, so a newer installer upgrades in place.
pub const APP_ID: &str = "{B57E1ED4-5D15-42AE-ABCD-AF189A96ADA9}";
/// Where Inno Setup records an install, under `HKEY_LOCAL_MACHINE` for all users or `HKEY_CURRENT_USER` for one.
pub const UNINSTALL_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{B57E1ED4-5D15-42AE-ABCD-AF189A96ADA9}_is1";

/// Whom an installed copy is for: the installer keeps each kind's record in its own part of the registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstalledFor {
    /// The person who installed it, in a folder of theirs.
    OneUser,
    /// Everyone on the computer, in a folder only administrators change.
    AllUsers,
}

/// The values written to the record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordValues {
    /// The name the app is listed under.
    pub display_name: String,
    /// The full version text shown beside the name.
    pub display_version: String,
    /// The major version number.
    pub major: u32,
    /// The minor version number.
    pub minor: u32,
}

impl RecordValues {
    /// The values the record holds for `version`, under the app's display name.
    #[must_use]
    pub fn for_version(version: &Version) -> Self {
        Self {
            display_name: APP_DISPLAY.to_owned(),
            display_version: version.to_string(),
            major: u32::try_from(version.major).unwrap_or(u32::MAX),
            minor: u32::try_from(version.minor).unwrap_or(u32::MAX),
        }
    }
}

/// The system's record of an installed copy.
pub trait InstallRecord {
    /// The folder the installer put the program in, when it is installed.
    ///
    /// # Errors
    /// When the record cannot be read.
    fn installed_folder(&self) -> Result<Option<PathBuf>, String>;
    /// The version text the record holds, when there is one.
    ///
    /// # Errors
    /// When the record cannot be read.
    fn version(&self) -> Result<Option<String>, String>;
    /// Writes every value, `DisplayVersion` last, so a partial failure is retried next start.
    ///
    /// # Errors
    /// When a value cannot be written.
    fn write(&self, values: &RecordValues) -> Result<(), String>;
}

/// What bringing the record up to date did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Registration {
    /// The record was changed to the running version.
    Updated,
    /// The record already held the running version.
    AlreadyRight,
    /// The running copy is not the installed one, so the record was left alone.
    PortableElsewhere,
    /// No installed-app record exists.
    NotRegistered,
}

/// Brings the record to the version `version` gives, when the running program is the installed one.
/// The version is asked for only then, so a copy that isn't the installed one never reads it.
///
/// # Errors
/// When the record cannot be read or written, or the version cannot be found.
pub fn sync_registration(
    record: &dyn InstallRecord,
    program_folder: &Path,
    version: &dyn Fn() -> Result<Version, String>,
) -> Result<Registration, String> {
    let Some(installed) = record.installed_folder()? else {
        return Ok(Registration::NotRegistered);
    };
    if !same_folder(&installed, program_folder) {
        return Ok(Registration::PortableElsewhere);
    }
    let version = version()?;
    if record.version()?.as_deref() == Some(version.to_string().as_str()) {
        return Ok(Registration::AlreadyRight);
    }
    record.write(&RecordValues::for_version(&version))?;
    tracing::info!(target: "selkar::update", %version, "installed-app record updated");
    Ok(Registration::Updated)
}

/// Whether the program in `program_folder` is the copy the installer put in place.
///
/// # Errors
/// When the record cannot be read.
pub fn is_installed_copy(record: &dyn InstallRecord, program_folder: &Path) -> Result<bool, String> {
    Ok(record
        .installed_folder()?
        .is_some_and(|installed| same_folder(&installed, program_folder)))
}

/// Whom the copy in `program_folder` was installed for; `None` for a portable one. A record that can't be read is logged
/// and counts as absent.
pub fn installed_for(
    program_folder: &Path,
    one_user: &dyn InstallRecord,
    all_users: &dyn InstallRecord,
) -> Option<InstalledFor> {
    [(one_user, InstalledFor::OneUser), (all_users, InstalledFor::AllUsers)]
        .into_iter()
        .find(|(record, _)| {
            is_installed_copy(*record, program_folder).unwrap_or_else(|error| {
                tracing::warn!(target: "selkar::update", %error, "an installed-app record couldn't be read; it counts as absent");
                false
            })
        })
        .map(|(_, whom)| whom)
}

/// Whether the installed copy runs a version other than its record says. An update that swapped
/// only the program would leave that state, so the installer's other work (shortcuts, uninstaller)
/// would still be the old version's; the updater therefore always runs the installer for it.
///
/// # Errors
/// When the record cannot be read.
pub fn is_behind_its_program(
    record: &dyn InstallRecord,
    program_folder: &Path,
    running: &Version,
) -> Result<bool, String> {
    if !is_installed_copy(record, program_folder)? {
        return Ok(false);
    }
    Ok(record.version()?.as_deref() != Some(running.to_string().as_str()))
}

/// Equal ignoring case and trailing separators (Windows paths).
pub(crate) fn same_folder(a: &Path, b: &Path) -> bool {
    let normal = |path: &Path| {
        path.to_string_lossy()
            .trim_end_matches(['\\', '/'])
            .replace('/', "\\")
            .to_lowercase()
    };
    normal(a) == normal(b)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    #[derive(Default)]
    struct Fake {
        folder: Option<PathBuf>,
        version: RefCell<Option<String>>,
        writes: RefCell<Vec<RecordValues>>,
    }

    impl InstallRecord for Fake {
        fn installed_folder(&self) -> Result<Option<PathBuf>, String> {
            Ok(self.folder.clone())
        }
        fn version(&self) -> Result<Option<String>, String> {
            Ok(self.version.borrow().clone())
        }
        fn write(&self, values: &RecordValues) -> Result<(), String> {
            *self.version.borrow_mut() = Some(values.display_version.clone());
            self.writes.borrow_mut().push(values.clone());
            Ok(())
        }
    }

    fn installed(version: &str) -> Fake {
        Fake {
            folder: Some(PathBuf::from(r"C:\Users\x\AppData\Local\Programs\selkar\")),
            version: RefCell::new(Some(version.to_owned())),
            ..Fake::default()
        }
    }

    const RUNNING: &str = r"c:\users\x\appdata\local\programs\SELKAR";

    #[test]
    fn updates_a_stale_record() {
        let record = installed("0.1.0");
        assert_eq!(
            sync_registration(&record, Path::new(RUNNING), &|| Ok(Version::new(0, 2, 0))),
            Ok(Registration::Updated)
        );
        assert_eq!(
            record.writes.borrow()[0],
            RecordValues {
                display_name: "Selkar".to_owned(),
                display_version: "0.2.0".to_owned(),
                major: 0,
                minor: 2
            }
        );
    }

    #[test]
    fn leaves_a_right_record() {
        let record = installed("0.2.0");
        assert_eq!(
            sync_registration(&record, Path::new(RUNNING), &|| Ok(Version::new(0, 2, 0))),
            Ok(Registration::AlreadyRight)
        );
        assert!(record.writes.borrow().is_empty());
    }

    #[test]
    fn a_portable_copy_elsewhere_never_writes() {
        let record = installed("0.1.0");
        let result = sync_registration(&record, Path::new(r"D:\tools"), &|| Ok(Version::new(0, 2, 0)));
        assert_eq!(result, Ok(Registration::PortableElsewhere));
        assert!(record.writes.borrow().is_empty());
    }

    #[test]
    fn nothing_registered() {
        assert_eq!(
            sync_registration(&Fake::default(), Path::new(RUNNING), &|| Ok(Version::new(0, 2, 0))),
            Ok(Registration::NotRegistered)
        );
    }

    /// The installer script must use the same id, or updates would write to a key nobody reads.
    #[test]
    fn the_key_matches_the_installers_app_id() {
        let script = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../packaging/windows/selkar.iss"
        ));
        let id = APP_ID.trim_start_matches('{').trim_end_matches('}');
        assert!(
            script.contains(&format!("AppId={{{{{id}}}")),
            "the .iss AppId must be {APP_ID}"
        );
        assert!(UNINSTALL_KEY.ends_with(&format!("{APP_ID}_is1")));
    }

    #[test]
    fn only_the_registered_folder_is_the_installed_copy() {
        let record = Fake {
            folder: Some(PathBuf::from(RUNNING)),
            ..Fake::default()
        };
        assert_eq!(is_installed_copy(&record, Path::new(RUNNING)), Ok(true));
        assert_eq!(is_installed_copy(&record, Path::new(r"D:\tools")), Ok(false));
        assert_eq!(is_installed_copy(&Fake::default(), Path::new(RUNNING)), Ok(false));
    }

    #[test]
    fn a_copy_is_for_whomever_its_record_says() {
        let (here, none) = (installed("0.1.0"), Fake::default());
        assert_eq!(
            installed_for(Path::new(RUNNING), &here, &none),
            Some(InstalledFor::OneUser)
        );
        assert_eq!(
            installed_for(Path::new(RUNNING), &none, &here),
            Some(InstalledFor::AllUsers)
        );
        assert_eq!(installed_for(Path::new(r"D:\tools"), &here, &here), None);
    }

    #[test]
    fn a_record_at_another_version_is_behind_its_program() {
        let record = Fake {
            folder: Some(PathBuf::from(RUNNING)),
            ..Fake::default()
        };
        *record.version.borrow_mut() = Some("0.1.0".to_owned());
        assert_eq!(
            is_behind_its_program(&record, Path::new(RUNNING), &Version::new(0, 2, 0)),
            Ok(true)
        );
        assert_eq!(
            is_behind_its_program(&record, Path::new(r"D:\tools"), &Version::new(0, 2, 0)),
            Ok(false)
        );
        *record.version.borrow_mut() = Some("0.2.0".to_owned());
        assert_eq!(
            is_behind_its_program(&record, Path::new(RUNNING), &Version::new(0, 2, 0)),
            Ok(false)
        );
    }
}
