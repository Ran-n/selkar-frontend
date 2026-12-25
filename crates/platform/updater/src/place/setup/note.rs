/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:12:00.838260
+ Revised: 	2026/12/25 00:19:33.105570
*/

//! The pending note the installer leaves: what it says about a setup that stopped, and whether a setup
//! still running is one that stopped. The note is written before a setup starts and gains the setup's process
//! id once it has started; the setup deletes it when it finishes. An administrator's setup is noted once it has started, and
//! keeps its process id in the program's folder ([`ADMIN_PID`]).

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::install::at_work::{admin_setup_running, read_note_text, running_since};
use crate::registration::same_folder;
use crate::{ADMIN_PID, PENDING_NOTE, PendingSetup};
use selkar_desktop::create_fresh;
use semver::Version;

const LOG: &str = "selkar::update";
/// Where a stopped setup's log is kept, out of the downloads' age-based clean-up while its offer shows.
const FAILED_LOG: &str = "selkar-failed-setup.log";

/// How long a start waits for a setup that is still running: one that stopped opens the app just before it ends.
const LAST_MOMENTS: Duration = Duration::from_secs(3);

/// Writes the note, as a file created fresh.
pub(super) fn write_note(note: &Path, pending: &PendingSetup) -> io::Result<()> {
    create_fresh(note)?.write_all(pending.to_text().as_bytes())
}

/// Adds the started setup's process id to the note, so a setup still running isn't read as stopped.
/// A failure is logged: the setup runs regardless, and only the app's view of it depends on the note.
pub(super) fn note_pid(note: &Path, pending: &PendingSetup, pid: u32) {
    let started = PendingSetup {
        pid: Some(pid),
        ..pending.clone()
    };
    if let Err(error) = write_note(note, &started) {
        tracing::warn!(target: LOG, "the installer's process id couldn't be noted: {error}");
    }
}

/// The setup that stopped before it finished, from the note it left. A note for the running version
/// or an older one is from a setup that finished and only failed to delete it. A note whose setup is
/// still running is left in place: that setup is not stopped. `home` is the program's folder, where an administrator's
/// setup keeps its process id. It may wait for some seconds, so it belongs on a thread of its own.
pub fn failed_setup(updates: &Path, home: &Path, running: &Version) -> Option<PendingSetup> {
    failed_setup_within(updates, home, running, LAST_MOMENTS)
}

fn failed_setup_within(updates: &Path, home: &Path, running: &Version, wait: Duration) -> Option<PendingSetup> {
    let note = updates.join(PENDING_NOTE);
    let pending = read_note(&note).filter(|pending| {
        // a portable copy and an installed one share the note's folder
        let is_ours = same_folder(&pending.home, home);
        if !is_ours {
            tracing::info!(target: LOG, "the installer's note is another copy's; it stays");
        }
        is_ours
    })?;
    if pending.version <= *running {
        remove_note(&note);
        tracing::info!(target: LOG, "the installer finished but left its note; removed");
        return None;
    }
    let at_work = || setup_running(&note, &pending) || admin_setup_running(&home.join(ADMIN_PID));
    if still_running_after(wait, &at_work) {
        tracing::info!(target: LOG, "the installer for {} is still running; its note stays", pending.version);
        return None;
    }
    remove_note(&note);
    tracing::error!(target: LOG, "the installer for {} stopped before it finished", pending.version);
    Some(PendingSetup {
        log: keep_log(updates, &pending.log),
        ..pending
    })
}

/// The note, when there is one; a damaged one is removed.
fn read_note(note: &Path) -> Option<PendingSetup> {
    let text = match read_note_text(note) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(error) => {
            tracing::warn!(target: LOG, "the installer's note couldn't be read: {error}");
            return None;
        }
    };
    let pending = PendingSetup::parse(&text);
    if pending.is_none() {
        remove_note(note);
        tracing::warn!(target: LOG, "the installer's note was damaged; it was removed");
    }
    pending
}

/// Whether the note's setup is still running: its process is alive and was started no later than the
/// note was last written (the process id is written after the start). No process id means no proof of
/// a running setup, so the note counts as stopped.
fn setup_running(note: &Path, pending: &PendingSetup) -> bool {
    pending.pid.is_some_and(|pid| running_since(pid, note))
}

/// Whether `running` still holds after at most `wait`.
fn still_running_after(wait: Duration, running: &dyn Fn() -> bool) -> bool {
    let deadline = Instant::now() + wait;
    while running() {
        if Instant::now() >= deadline {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

/// The stopped setup's log under a name the clean-up leaves; where it was when it can't be moved.
fn keep_log(updates: &Path, log: &Path) -> PathBuf {
    if log.parent() != Some(updates) {
        return log.to_owned(); // an administrator's: it stays beside the program
    }
    let kept = updates.join(FAILED_LOG);
    match std::fs::rename(log, &kept) {
        Ok(()) => kept,
        Err(error) if error.kind() == io::ErrorKind::NotFound => log.to_owned(),
        Err(error) => {
            tracing::warn!(target: LOG, "the failed installer's log couldn't be kept: {error}");
            log.to_owned()
        }
    }
}

/// A note for a setup that never started would be read at the next start as one that stopped part-way.
pub(super) fn discard_note(note: &Path) {
    remove_note(note);
}

/// Removes the note; a note that is already gone is nothing to report.
fn remove_note(note: &Path) {
    match std::fs::remove_file(note) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => tracing::warn!(target: LOG, "the installer's note couldn't be removed: {error}"),
    }
}

#[cfg(test)]
mod tests;
