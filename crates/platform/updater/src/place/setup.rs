/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:35:20.153709
+ Revised: 	2026/12/25 01:49:44.006593
*/

//! An installed copy updates through its installer, so the shortcuts, the uninstaller and the
//! installed-app record are renewed with the program. The setup waits for this copy to end, installs, and opens the app
//! again.
//!
//! One person's own copy keeps the verified setup until the app closes, then runs it without a window. The copy of
//! everyone on the computer needs an administrator: its setup is started while the app is still open, by the
//! administrator's run (`super::helper`), so a person who says no to Windows' question has lost nothing.
//!
//! A note in the download folder says a setup started. One's own setup deletes it when it finishes; an administrator's
//! leaves it, since the version then running tells. A note still there at the next start of the old version means the
//! setup stopped part-way, unless its process is still running.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use crate::install::at_work::admin_setup_running;
use crate::{
    ADMIN_LOG, ADMIN_PID, HelperReason, InstallError, InstalledFor, PENDING_NOTE, PendingSetup, Reopen, Replacer,
    RunningCopy, SetupRun, Staged, copy_has_hash, run_elevated_replace, setup_log_name, staged_setup_name,
};
use selkar_desktop::{copy_fresh, create_fresh, launch_detached_pid, run_elevated};
use semver::Version;

pub use note::failed_setup;
use note::{discard_note, note_pid, write_note};

mod note;

const LOG: &str = "selkar::update";

/// A setup kept for the restart.
#[derive(Debug, Clone)]
struct Kept {
    path: PathBuf,
    blake3: String,
    signature: String,
    version: Version,
    page: String,
}

impl Staged for Kept {
    fn path(&self) -> &Path {
        &self.path
    }

    fn blake3(&self) -> &str {
        &self.blake3
    }

    fn signature(&self) -> &str {
        &self.signature
    }

    fn release(&self) -> Option<(&Version, &str)> {
        Some((&self.version, &self.page))
    }
}

/// Runs a program as an administrator and gives its exit code. A port, so that no test asks for one.
type ElevatedRun = fn(&Path, &[String]) -> io::Result<u32>;

/// The installed copy's way to update.
pub struct RunSetup {
    program: PathBuf,
    installed_for: InstalledFor,
    /// The download folder, where the setup, its log and the note are kept.
    updates: PathBuf,
    kept: Mutex<Option<Kept>>,
    elevate: ElevatedRun,
}

impl RunSetup {
    pub fn new(program: PathBuf, installed_for: InstalledFor, updates: PathBuf) -> Self {
        Self {
            program,
            installed_for,
            updates,
            kept: Mutex::new(None),
            elevate: run_elevated,
        }
    }

    /// The folder the installed program is in.
    fn folder(&self) -> &Path {
        self.program.parent().unwrap_or_else(|| Path::new(""))
    }

    fn kept(&self) -> Option<Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Has the administrator's run start everyone's setup, which then waits for this copy to end. The note is written only
    /// once it has started: an app closed while Windows is still asking must not leave one behind. Without the note only
    /// the word of a setup that stops is lost, so a failure to write it is logged.
    fn start_as_administrator(&self, setup: &Kept) -> Result<(), InstallError> {
        // the administrator's run would refuse a second one too, but only after Windows has asked
        if admin_setup_running(&self.folder().join(ADMIN_PID)) {
            return Err(InstallError::Administrator {
                reason: Some(HelperReason::Setup),
                detail: "another setup is at work in this folder".to_owned(),
            });
        }
        tracing::info!(target: LOG, "asking for administrator rights to install {}", setup.version);
        run_elevated_replace(&self.program, setup, &self.elevate)?;
        if let Err(error) = write_note(&self.updates.join(PENDING_NOTE), &self.pending(setup)) {
            tracing::warn!(target: LOG, "the installer's start couldn't be noted: {error}");
        }
        Ok(())
    }

    /// Starts one's own kept setup, checked again first: the folder is the person's. Its note is written before it, and
    /// removed again if it never starts.
    fn start_kept(&self) -> Result<(), InstallError> {
        let kept = self
            .kept()
            .ok_or_else(|| InstallError::Replace("no setup is kept".to_owned()))?;
        copy_has_hash(&kept.path, &kept.blake3).map_err(failed)?;
        let note = self.updates.join(PENDING_NOTE);
        let pending = self.pending(&kept);
        tracing::info!(target: LOG, "starting the installer for {}", kept.version);
        write_note(&note, &pending)
            .and_then(|()| self.launch(&kept.path, &note, &pending))
            .inspect_err(|_| discard_note(&note))
            .map_err(failed)
    }

    /// What the note says of the kept setup before it runs.
    fn pending(&self, kept: &Kept) -> PendingSetup {
        PendingSetup {
            version: kept.version.clone(),
            page: kept.page.clone(),
            log: match self.installed_for {
                InstalledFor::OneUser => self.updates.join(setup_log_name(&kept.version)),
                InstalledFor::AllUsers => self.folder().join(ADMIN_LOG),
            },
            home: self.folder().to_owned(),
            pid: None,
        }
    }

    /// Starts the setup as this user, then writes its process id into the note.
    fn launch(&self, setup: &Path, note: &Path, pending: &PendingSetup) -> io::Result<()> {
        let run = SetupRun {
            folder: self.folder(),
            log: &pending.log,
            note,
            running: RunningCopy::WaitForItToQuit,
            installed_for: self.installed_for,
            reopen: Reopen::Yes,
        };
        let pid = launch_detached_pid(setup, &run.arguments())?;
        note_pid(note, pending, pid);
        Ok(())
    }

    /// Tells the next start that the kept setup never ran, as if it had stopped: its note, and why in its log.
    fn leave_word(&self, error: &InstallError) {
        let Some(kept) = self.kept() else { return };
        let pending = self.pending(&kept);
        let said = create_fresh(&pending.log)
            .and_then(|mut file| writeln!(file, "The installer could not be started: {error}"))
            .and_then(|()| write_note(&self.updates.join(PENDING_NOTE), &pending));
        if let Err(error) = said {
            tracing::warn!(target: LOG, "the failed start couldn't be noted: {error}");
        }
    }
}

impl Replacer for RunSetup {
    /// Keeps a copy of the verified setup under its download name, checked against the signed hash. Everyone's copy has
    /// it started at once, as an administrator.
    fn replace(&self, file: &dyn Staged) -> Result<(), InstallError> {
        let (version, page) = file
            .release()
            .ok_or_else(|| InstallError::Replace("not a release's setup".to_owned()))?;
        let path = self.updates.join(staged_setup_name(version));
        copy_fresh(file.path(), &path).map_err(failed)?;
        copy_has_hash(&path, file.blake3()).map_err(failed)?;
        let kept = Kept {
            path,
            blake3: file.blake3().to_owned(),
            signature: file.signature().to_owned(),
            version: version.clone(),
            page: page.to_owned(),
        };
        if self.installed_for == InstalledFor::AllUsers {
            return self.start_as_administrator(&kept);
        }
        *self.kept.lock().unwrap_or_else(PoisonError::into_inner) = Some(kept);
        tracing::info!(target: LOG, "installer kept for the restart: {version}");
        Ok(())
    }

    /// One's own setup starts now; an administrator's is already waiting for this copy to end.
    fn restart(&self, _program: &Path, _arguments: &[String]) -> io::Result<()> {
        if self.installed_for == InstalledFor::AllUsers {
            return Ok(());
        }
        self.start_kept().map_err(|error| {
            self.leave_word(&error);
            io::Error::other(error)
        })
    }

    fn installs_on_restart(&self) -> bool {
        true
    }
}

fn failed(error: io::Error) -> InstallError {
    InstallError::Replace(error.to_string())
}

#[cfg(test)]
mod tests;
