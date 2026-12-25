/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:12:02.391718
+ Revised: 	2026/12/25 01:49:44.064056
*/

use crate::signature::hashes::digest;

use super::*;

/// One person's own copy, in `C:\app`.
fn own_copy(updates: &Path) -> RunSetup {
    RunSetup::new(
        PathBuf::from(r"C:\app\selkar.exe"),
        InstalledFor::OneUser,
        updates.to_owned(),
    )
}

struct Downloaded {
    path: PathBuf,
    blake3: String,
    version: Version,
}

impl Staged for Downloaded {
    fn path(&self) -> &Path {
        &self.path
    }

    fn blake3(&self) -> &str {
        &self.blake3
    }

    fn signature(&self) -> &'static str {
        ""
    }

    fn release(&self) -> Option<(&Version, &str)> {
        Some((&self.version, "https://example.invalid/v1.2.0"))
    }
}

fn downloaded(folder: &Path, bytes: &[u8]) -> Downloaded {
    let path = folder.join("selkar-update-download");
    std::fs::write(&path, bytes).expect("the download");
    Downloaded {
        path,
        blake3: digest(bytes).blake3_hex(),
        version: Version::new(1, 2, 0),
    }
}

#[test]
fn the_verified_setup_is_kept_under_its_download_name() {
    let updates = tempfile::tempdir().expect("a folder");
    let setup = own_copy(updates.path());
    setup.replace(&downloaded(updates.path(), b"setup")).expect("kept");
    let kept = updates.path().join("selkar-update-setup-1.2.0.exe");
    assert_eq!(std::fs::read(kept).expect("the kept setup"), b"setup");
}

#[test]
fn a_kept_setup_changed_since_is_never_started() {
    let updates = tempfile::tempdir().expect("a folder");
    let setup = own_copy(updates.path());
    setup.replace(&downloaded(updates.path(), b"setup")).expect("kept");
    std::fs::write(updates.path().join("selkar-update-setup-1.2.0.exe"), b"changed").expect("tampered");
    let error = setup.start_kept().expect_err("refused");
    assert!(error.to_string().contains("signed checksum"), "{error}");
    assert!(
        !updates.path().join(PENDING_NOTE).exists(),
        "no note for a setup that never ran"
    );
}

#[test]
fn a_file_with_no_release_is_refused_and_nothing_is_kept() {
    struct Bare<'a>(&'a Downloaded);
    impl Staged for Bare<'_> {
        fn path(&self) -> &Path {
            self.0.path()
        }
        fn blake3(&self) -> &'static str {
            ""
        }
        fn signature(&self) -> &'static str {
            ""
        }
    }
    let updates = tempfile::tempdir().expect("a folder");
    let setup = own_copy(updates.path());
    let bare = Downloaded {
        path: updates.path().join("x"),
        blake3: String::new(),
        version: Version::new(0, 0, 0),
    };
    assert!(matches!(setup.replace(&Bare(&bare)), Err(InstallError::Replace(_))));
    assert!(setup.start_kept().is_err(), "nothing kept");
}

#[test]
fn a_setup_that_could_not_start_is_told_at_the_next_start() {
    let updates = tempfile::tempdir().expect("a folder");
    let setup = own_copy(updates.path());
    setup.replace(&downloaded(updates.path(), b"setup")).expect("kept");
    std::fs::remove_file(updates.path().join("selkar-update-setup-1.2.0.exe")).expect("quarantined");
    setup.restart(Path::new(""), &[]).expect_err("gone");
    let told = failed_setup(updates.path(), Path::new(r"C:\app"), &Version::new(1, 1, 0)).expect("told");
    assert_eq!(told.version, Version::new(1, 2, 0));
    let log = std::fs::read_to_string(told.log).expect("its log");
    assert!(log.starts_with("The installer could not be started"), "{log}");
}

#[test]
fn a_portable_copy_leaves_the_note_of_the_installed_one() {
    let updates = tempfile::tempdir().expect("a folder");
    let setup = shared_copy(updates.path(), |_, _| Ok(0));
    setup.replace(&downloaded(updates.path(), b"setup")).expect("started");
    for running in [Version::new(1, 1, 0), Version::new(1, 2, 0)] {
        assert_eq!(failed_setup(updates.path(), Path::new("elsewhere"), &running), None);
        assert!(updates.path().join(PENDING_NOTE).exists());
    }
}

/// Everyone's copy, whose administrator's run ends as `elevate` says.
fn shared_copy(updates: &Path, elevate: ElevatedRun) -> RunSetup {
    RunSetup {
        elevate,
        ..RunSetup::new(
            updates.join("app").join("selkar.exe"),
            InstalledFor::AllUsers,
            updates.to_owned(),
        )
    }
}

#[test]
fn everyones_setup_starts_before_the_app_closes_and_only_once() {
    let updates = tempfile::tempdir().expect("a folder");
    let setup = shared_copy(updates.path(), |program, arguments| {
        assert!(program.ends_with("selkar.exe") && arguments[0] == "--replace-installed");
        Ok(0)
    });
    setup.replace(&downloaded(updates.path(), b"setup")).expect("started");
    let note = std::fs::read_to_string(updates.path().join(PENDING_NOTE)).expect("the note");
    let pending = PendingSetup::parse(&note).expect("readable");
    assert_eq!(pending.log, updates.path().join("app").join(ADMIN_LOG));
    setup.restart(Path::new(""), &[]).expect("nothing left to start");
}

#[test]
#[cfg(windows)]
fn no_administrator_is_asked_while_another_setup_is_at_work() {
    let updates = tempfile::tempdir().expect("a folder");
    let setup = shared_copy(updates.path(), |_, _| panic!("asked"));
    std::fs::create_dir(setup.folder()).expect("the program's folder");
    std::fs::write(setup.folder().join(ADMIN_PID), std::process::id().to_string()).expect("the process id");
    std::fs::write(updates.path().join(PENDING_NOTE), "the first one's").expect("the note");
    let answer = setup.replace(&downloaded(updates.path(), b"setup"));
    assert!(matches!(answer, Err(InstallError::Administrator { .. })), "{answer:?}");
    assert!(updates.path().join(PENDING_NOTE).exists(), "the first one's note stays");
}

#[test]
fn a_no_to_windows_question_leaves_no_word_of_a_stopped_setup() {
    let updates = tempfile::tempdir().expect("a folder");
    let setup = shared_copy(updates.path(), |_, _| {
        Err(io::Error::from_raw_os_error(selkar_desktop::ERROR_CANCELLED))
    });
    let answer = setup.replace(&downloaded(updates.path(), b"setup"));
    assert_eq!(answer, Err(InstallError::NoPermission));
    assert!(!updates.path().join(PENDING_NOTE).exists());
}
