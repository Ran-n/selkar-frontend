/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 17:10:49.010956
+ Revised: 	2026/12/25 00:19:33.007544
*/

//! An installed copy updates through its installer, so the shortcuts, the uninstaller and the
//! installed-app record are renewed with the program. The verified setup is kept until the app
//! closes, then run without a window; it waits for this copy to end, installs, and reopens the app
//! as a window (Selkar has no tray, so there is no other way to come back).
//! A note left beside it says a setup was started: the setup deletes it when it finishes, so a
//! note still there at the next start means the setup stopped part-way.

use std::path::{Path, PathBuf};

use semver::Version;

use crate::registration::InstalledFor;

/// Every setup run with no window and no question: an error ends it instead of asking.
const SILENT: [&str; 3] = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"];

/// How long the setup waits for the closing copy to end, in seconds. It ends in a second or two;
/// past this the setup stops, changing nothing, and reopens the app.
const QUIT_WAIT_SECONDS: u32 = 60;

/// What the setup does about the copy that is running in the folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunningCopy {
    /// It is closing to update: wait for it to end by itself.
    WaitForItToQuit,
    /// It stays open: close it the way any reinstall does.
    CloseIt,
}

/// Whether the app comes back once the setup ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reopen {
    /// It opens again, as the person's own.
    Yes,
    /// It doesn't: the setup runs as another account, which would open it as theirs.
    No,
}

/// One silent run of the setup.
#[derive(Debug, Clone, Copy)]
pub struct SetupRun<'a> {
    /// The folder the installed copy is in: the setup installs there, whatever it remembers.
    pub folder: &'a Path,
    /// Setup's own log, kept for a failure.
    pub log: &'a Path,
    /// The file the setup deletes when it finishes.
    pub note: &'a Path,
    /// What the setup does about the copy running in the folder.
    pub running: RunningCopy,
    /// Said to the setup, which would otherwise take its default (all users) on a computer that has both kinds.
    pub installed_for: InstalledFor,
    /// Whether the setup opens the app again.
    pub reopen: Reopen,
}

impl SetupRun<'_> {
    /// The setup's command line. `/WAITQUIT` makes it wait for the running copy to end before it
    /// replaces anything. The setup always reopens the app as a window when it ends, finished or not.
    #[must_use]
    pub fn arguments(&self) -> Vec<String> {
        let mut arguments: Vec<String> = SILENT.iter().map(|flag| (*flag).to_owned()).collect();
        arguments.push(mode_switch(self.installed_for).to_owned());
        arguments.push(format!("/DIR={}", self.folder.display()));
        arguments.push(format!("/LOG={}", self.log.display()));
        arguments.push(format!("/PENDING={}", self.note.display()));
        if self.running == RunningCopy::WaitForItToQuit {
            arguments.push(format!("/WAITQUIT={QUIT_WAIT_SECONDS}"));
        }
        if self.reopen == Reopen::No {
            arguments.push("/REOPEN=no".to_owned());
        }
        arguments
    }
}

/// Setup's own switch for the kind of installation.
fn mode_switch(installed_for: InstalledFor) -> &'static str {
    match installed_for {
        InstalledFor::OneUser => "/CURRENTUSER",
        InstalledFor::AllUsers => "/ALLUSERS",
    }
}

/// The log of an administrator's setup, in the program's own folder: another program could make a link of the person's
/// download folder, and lead an administrator's files elsewhere.
pub const ADMIN_LOG: &str = "selkar-update-setup.log";
/// The process id of an administrator's setup, beside its log. The setup deletes it when it finishes.
pub const ADMIN_PID: &str = "selkar-setup.pid";

/// The note's name in the download folder. Not a download's name, so the age-based clean-up
/// leaves it: it is read and deleted at the next start.
pub const PENDING_NOTE: &str = "selkar-setup-pending.txt";

/// What the note says: which version the setup was installing, its release page, its log, the folder of the copy it
/// updates, and the setup's process id once it has started (a fifth line, written after the start).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingSetup {
    /// The version the setup is installing.
    pub version: Version,
    /// The release page the version was offered from.
    pub page: String,
    /// Where the setup writes its log.
    pub log: PathBuf,
    /// The folder of the copy it updates: all of a person's copies share the folder the note is in.
    pub home: PathBuf,
    /// The setup's process id, once it has started.
    pub pid: Option<u32>,
}

impl PendingSetup {
    /// One line each: version, page, log, folder, and the process id when there is one.
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut text = format!(
            "{}\n{}\n{}\n{}\n",
            self.version,
            self.page,
            self.log.display(),
            self.home.display()
        );
        if let Some(pid) = self.pid {
            text.push_str(&pid.to_string());
            text.push('\n');
        }
        text
    }

    /// The note read back; `None` for anything else, which the caller logs and deletes.
    pub fn parse(text: &str) -> Option<Self> {
        let mut lines = text.lines().map(str::trim);
        let version = Version::parse(lines.next()?).ok()?;
        let page = lines.next().filter(|page| page.starts_with("https://"))?.to_owned();
        let mut path = || lines.next().filter(|path| !path.is_empty()).map(PathBuf::from);
        let (log, home) = (path()?, path()?);
        // A process id that doesn't read as a number is no id at all; the rest of the note still counts.
        let pid = lines.next().and_then(|line| line.parse().ok());
        Some(Self {
            version,
            page,
            log,
            home,
            pid,
        })
    }
}

/// The setup's download name in the download folder; downloads' age-based clean-up removes it later.
#[must_use]
pub fn staged_setup_name(version: &Version) -> String {
    format!("{}setup-{version}.exe", super::DOWNLOAD_PREFIX)
}

/// Its log's name, beside it.
#[must_use]
pub fn setup_log_name(version: &Version) -> String {
    format!("{}setup-{version}.log", super::DOWNLOAD_PREFIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_setup_runs_silent_into_the_running_folder_and_waits_for_the_copy() {
        let run = SetupRun {
            folder: Path::new(r"C:\Users\x\AppData\Local\Programs\selkar"),
            log: Path::new(r"C:\cache\updates\setup.log"),
            note: Path::new(r"C:\cache\updates\selkar-setup-pending.txt"),
            running: RunningCopy::WaitForItToQuit,
            installed_for: InstalledFor::OneUser,
            reopen: Reopen::Yes,
        };
        assert_eq!(
            run.arguments(),
            [
                "/VERYSILENT",
                "/SUPPRESSMSGBOXES",
                "/NORESTART",
                "/CURRENTUSER",
                r"/DIR=C:\Users\x\AppData\Local\Programs\selkar",
                r"/LOG=C:\cache\updates\setup.log",
                r"/PENDING=C:\cache\updates\selkar-setup-pending.txt",
                "/WAITQUIT=60",
            ]
        );
        let other = SetupRun {
            running: RunningCopy::CloseIt,
            installed_for: InstalledFor::AllUsers,
            reopen: Reopen::No,
            ..run
        }
        .arguments();
        for said in ["/ALLUSERS", "/REOPEN=no"] {
            assert!(other.contains(&said.to_owned()), "{other:?}");
        }
        assert!(
            !other.iter().any(|argument| argument.starts_with("/WAITQUIT")),
            "{other:?}"
        );
    }

    #[test]
    fn the_note_reads_back_what_was_written() {
        let note = PendingSetup {
            version: Version::parse("1.2.0").unwrap(),
            page: "https://github.com/Ran-n/selkar-frontend/releases/tag/v1.2.0".to_owned(),
            log: PathBuf::from(r"C:\cache\updates\selkar-update-setup-1.2.0.log"),
            home: PathBuf::from(r"C:\Program Files\Selkar"),
            pid: None,
        };
        assert_eq!(PendingSetup::parse(&note.to_text()), Some(note.clone()));
        assert_eq!(
            PendingSetup::parse(&note.to_text().replace('\n', "\r\n")),
            Some(note.clone())
        );
        let started = PendingSetup {
            pid: Some(4242),
            ..note
        };
        assert_eq!(PendingSetup::parse(&started.to_text()), Some(started));
    }

    #[test]
    fn a_damaged_note_is_not_read() {
        for text in [
            "",
            "1.2.0",
            "not a version\nhttps://x\nlog\nhome",
            "1.2.0\nhttp://plain\nlog\nhome",
            "1.2.0\nhttps://x\n",
            "1.2.0\nhttps://x\nlog\n",
        ] {
            assert_eq!(PendingSetup::parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn the_setup_and_its_log_are_cleaned_like_downloads() {
        let version = Version::parse("1.2.0").unwrap();
        assert_eq!(staged_setup_name(&version), "selkar-update-setup-1.2.0.exe");
        assert_eq!(setup_log_name(&version), "selkar-update-setup-1.2.0.log");
        assert!(!PENDING_NOTE.starts_with(super::super::DOWNLOAD_PREFIX));
    }
}
