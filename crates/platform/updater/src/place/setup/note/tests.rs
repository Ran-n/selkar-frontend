/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:12:03.850821
+ Revised: 	2026/12/25 00:36:21.422665
*/

use std::fs::{File, FileTimes};
use std::time::{Duration, SystemTime};

use crate::setup_log_name;

use super::*;

/// The program's folder in the notes below, which holds no process id.
const HOME: &str = "no such folder";

/// The answer without the wait for a setup in its last moments.
fn read_at(updates: &Path, home: &Path, running: &Version) -> Option<PendingSetup> {
    failed_setup_within(updates, home, running, Duration::ZERO)
}

/// A pending note for 1.2.0 with no process id yet, its log beside the folder's files.
fn pending_for(folder: &Path) -> PendingSetup {
    PendingSetup {
        version: Version::new(1, 2, 0),
        page: "https://example.invalid/v1.2.0".to_owned(),
        log: folder.join(setup_log_name(&Version::new(1, 2, 0))),
        home: PathBuf::from(HOME),
        pid: None,
    }
}

#[test]
fn a_note_left_behind_is_read_once_with_its_log_kept() {
    let updates = tempfile::tempdir().expect("a folder");
    let running = Version::new(1, 1, 0);
    let pending = pending_for(updates.path());
    std::fs::write(&pending.log, "the log").expect("the log");
    std::fs::write(updates.path().join(PENDING_NOTE), pending.to_text()).expect("the note");
    let kept_log = updates.path().join(FAILED_LOG);
    assert_eq!(
        read_at(updates.path(), Path::new(HOME), &running),
        Some(PendingSetup {
            log: kept_log.clone(),
            ..pending
        })
    );
    assert_eq!(std::fs::read_to_string(&kept_log).expect("the kept log"), "the log");
    assert_eq!(
        read_at(updates.path(), Path::new(HOME), &running),
        None,
        "deleted once read"
    );
}

#[test]
fn a_damaged_note_is_removed_and_gives_nothing() {
    let updates = tempfile::tempdir().expect("a folder");
    std::fs::write(updates.path().join(PENDING_NOTE), "garbage").expect("the note");
    assert_eq!(read_at(updates.path(), Path::new(HOME), &Version::new(1, 0, 0)), None);
    assert!(!updates.path().join(PENDING_NOTE).exists());
}

#[test]
fn a_note_for_the_version_running_now_is_from_a_setup_that_finished() {
    let updates = tempfile::tempdir().expect("a folder");
    std::fs::write(updates.path().join(PENDING_NOTE), pending_for(updates.path()).to_text()).expect("the note");
    assert_eq!(read_at(updates.path(), Path::new(HOME), &Version::new(1, 2, 0)), None);
    assert!(!updates.path().join(PENDING_NOTE).exists());
}

#[test]
fn a_note_without_a_process_id_counts_as_a_stopped_setup() {
    let updates = tempfile::tempdir().expect("a folder");
    std::fs::write(updates.path().join(PENDING_NOTE), pending_for(updates.path()).to_text()).expect("the note");
    assert!(read_at(updates.path(), Path::new(HOME), &Version::new(1, 1, 0)).is_some());
}

#[test]
#[cfg(windows)]
fn a_note_whose_setup_is_still_running_is_left_in_place() {
    let updates = tempfile::tempdir().expect("a folder");
    let pending = PendingSetup {
        pid: Some(std::process::id()),
        ..pending_for(updates.path())
    };
    let note = updates.path().join(PENDING_NOTE);
    std::fs::write(&note, pending.to_text()).expect("the note");
    assert_eq!(read_at(updates.path(), Path::new(HOME), &Version::new(1, 1, 0)), None);
    assert!(note.exists(), "a setup still running keeps its note");
}

#[test]
#[cfg(windows)]
fn a_note_whose_setup_has_ended_is_read_as_stopped() {
    let updates = tempfile::tempdir().expect("a folder");
    let mut child = std::process::Command::new("cmd")
        .args(["/C", "exit 0"])
        .spawn()
        .expect("a child");
    let pid = child.id();
    child.wait().expect("the child ends");
    let pending = PendingSetup {
        pid: Some(pid),
        ..pending_for(updates.path())
    };
    let note = updates.path().join(PENDING_NOTE);
    std::fs::write(&note, pending.to_text()).expect("the note");
    assert_eq!(
        read_at(updates.path(), Path::new(HOME), &Version::new(1, 1, 0)).map(|read| read.pid),
        Some(Some(pid))
    );
    assert!(!note.exists());
}

#[test]
#[cfg(windows)]
fn a_process_id_reused_after_the_note_was_written_is_not_the_setup() {
    let updates = tempfile::tempdir().expect("a folder");
    let pending = PendingSetup {
        pid: Some(std::process::id()),
        ..pending_for(updates.path())
    };
    let note = updates.path().join(PENDING_NOTE);
    std::fs::write(&note, pending.to_text()).expect("the note");
    let hour_ago = SystemTime::now() - Duration::from_hours(1);
    File::options()
        .write(true)
        .open(&note)
        .expect("the note")
        .set_times(FileTimes::new().set_modified(hour_ago))
        .expect("the note's time");
    assert!(
        read_at(updates.path(), Path::new(HOME), &Version::new(1, 1, 0)).is_some(),
        "the id is someone else's now"
    );
}

#[test]
#[cfg(windows)]
fn an_administrators_setup_still_running_is_not_told_as_stopped() {
    let (updates, home) = (
        tempfile::tempdir().expect("a folder"),
        tempfile::tempdir().expect("a folder"),
    );
    let pending = PendingSetup {
        log: home.path().join(crate::ADMIN_LOG),
        home: home.path().to_owned(),
        ..pending_for(updates.path())
    };
    std::fs::write(updates.path().join(PENDING_NOTE), pending.to_text()).expect("the note");
    let old = Version::new(1, 1, 0);
    let started = home.path().join(ADMIN_PID);
    std::fs::write(&started, std::process::id().to_string()).expect("the process id");
    assert_eq!(read_at(updates.path(), home.path(), &old), None);
    std::fs::remove_file(&started).expect("ended");
    assert_eq!(
        read_at(updates.path(), home.path(), &old).map(|told| told.log),
        Some(pending.log)
    );
}

#[test]
fn a_setup_in_its_last_moments_is_waited_for() {
    let looks = std::cell::Cell::new(0);
    let ends_at_the_third_look = || {
        looks.set(looks.get() + 1);
        looks.get() < 3
    };
    assert!(!still_running_after(Duration::from_secs(30), &ends_at_the_third_look));
    assert!(still_running_after(Duration::ZERO, &|| true));
}
