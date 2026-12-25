/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:11:57.804155
+ Revised: 	2026/12/25 00:19:32.909743
*/

//! The setup branch of the administrator's run. A setup's checked bytes are written into the program's folder (an
//! administrator's place) and started detached with the installer's own switches. The helper doesn't wait for it: the
//! setup waits for the closing copy to end, and that copy ends only after this helper has. The setup's log and process id
//! stay in the same folder, so the app can tell a setup still running from one that stopped.

use semver::Version;

use super::{HelperPorts, Refusal, Scene, discard, home, write_checked};
use crate::install::at_work::admin_setup_running;
use crate::install::reason::HelperReason;
use crate::install::{ADMIN_LOG, ADMIN_PID, RunningCopy, SetupRun, staged_setup_name};
use crate::registration::InstalledFor;

/// Writes the checked setup into the program's folder and starts it for all users: only their copy comes here. One that
/// doesn't start is removed, so nothing is left to run later.
pub fn start_setup(bytes: &[u8], scene: &Scene, ports: &HelperPorts, version: &Version) -> Result<(), Refusal> {
    let folder = home(scene);
    let started = folder.join(ADMIN_PID);
    // as when a second open copy updates too: the first one's files, its temporary folder among them, are in use
    if admin_setup_running(&started) {
        return Err(Refusal::new(
            HelperReason::Setup,
            "another setup is at work in this folder",
        ));
    }
    let copy = folder.join(staged_setup_name(version));
    write_checked(&copy, bytes)
        .map_err(|error| Refusal::new(HelperReason::Setup, format!("the setup couldn't be written: {error}")))?;
    let run = SetupRun {
        folder,
        log: &folder.join(ADMIN_LOG),
        note: &started,
        running: RunningCopy::WaitForItToQuit,
        installed_for: InstalledFor::AllUsers,
        reopen: ports.reopen,
    };
    let pid = ports.setup.launch(&copy, &run.arguments()).map_err(|error| {
        discard(&copy);
        Refusal::new(HelperReason::Setup, format!("the setup couldn't be started: {error}"))
    })?;
    tracing::info!(target: "selkar::update", %version, pid, "the setup was started");
    // The setup runs from this copy, so the copy goes at the restart, like a replaced program.
    if let Err(error) = ports.ops.delete_at_restart(&copy) {
        tracing::warn!(target: "selkar::update", %error, "the setup's copy couldn't be scheduled for removal");
    }
    // The setup runs either way; only the app's view of it depends on this.
    if let Err(error) = write_checked(&started, pid.to_string().as_bytes()) {
        tracing::warn!(target: "selkar::update", %error, "the setup's process id couldn't be noted");
    }
    Ok(())
}
