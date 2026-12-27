/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:28.139619
+ Revised: 	2026/12/27 01:24:15.788754
*/

//! What the app uses: this copy's own way to update, from the check to the restart. A copy the installer put in place
//! runs the new version's installer, a portable copy swaps its program, and on Android the system installs the APK.

#[cfg(target_os = "android")]
mod android;
mod helper;
mod record;
#[cfg_attr(target_os = "android", expect(dead_code, reason = "Android installs APKs itself"))]
mod setup;
#[cfg(not(target_os = "android"))]
mod swap;

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, SystemTime};

use selkar_desktop::{launch_detached, remove_leftovers};
use selkar_network::{HttpClient, HttpOptions, UreqHttp};
use semver::Version;

pub use self::helper::replace_installed;
use self::record::WindowsRecord;
use crate::signature::trusted_keys;
use crate::{
    Build, DownloadError, DownloadJob, Form, InstallError, InstalledFor, Limits, Offer, PendingSetup, Progress,
    Replacer, SourceUrls, Status, Want, Watch, build, check, clean_leftovers, current_version, download,
    download_folder, forge_sources, install, installed_for, sync_registration,
};

const LOG: &str = "selkar::update";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const CHECK_TIMEOUT: Duration = Duration::from_secs(30);
/// A backstop only: the download has its own limits.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_mins(31);

/// Why an update wasn't made.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum UpdateError {
    /// The download failed or was refused.
    #[error(transparent)]
    Download(#[from] DownloadError),
    /// It was verified, but couldn't be put in place.
    #[error(transparent)]
    Install(#[from] InstallError),
}

/// This copy and how it updates. Its calls block, so they belong on a thread of their own.
pub struct Updater {
    build: Build,
    form: Form,
    version: Version,
    program: PathBuf,
    downloads: PathBuf,
    sources: SourceUrls,
    replacer: Arc<dyn Replacer>,
}

impl Updater {
    /// The updater of the running copy.
    #[must_use]
    pub fn of_this_copy() -> Self {
        let scratch = crate::overrides::value(crate::overrides::REPLACE_VAR).map(PathBuf::from);
        let program = scratch.clone().unwrap_or_else(program_path);
        let downloads = download_folder(&cache_dir());
        let installed = if scratch.is_none() { whose_copy(&program) } else { None };
        Self {
            build: build(),
            form: if installed.is_some() {
                Form::Setup
            } else {
                Form::Portable
            },
            version: current_version(),
            replacer: replacer(scratch, installed, &program, &downloads),
            program,
            downloads,
            sources: SourceUrls::current(),
        }
    }

    /// Whether this copy was built by a release or from source.
    #[must_use]
    pub fn build(&self) -> Build {
        self.build
    }

    /// The version it runs.
    #[must_use]
    pub fn version(&self) -> &Version {
        &self.version
    }

    /// Asks both forges for the newest release.
    #[must_use]
    pub fn check(&self, skipped: Option<&Version>) -> Status {
        let want = Want {
            build: self.build,
            form: self.form,
        };
        let sources = forge_sources(self.http(CHECK_TIMEOUT), &self.sources);
        check(want, &self.version, skipped, &sources)
    }

    /// Downloads and verifies the offered version and puts it in place. Setting `cancel` stops the download.
    ///
    /// # Errors
    /// [`UpdateError`] saying what stopped it; the running program is then as it was.
    pub fn update(
        &self,
        offer: &Offer,
        cancel: &AtomicBool,
        progress: &mut dyn FnMut(Progress),
    ) -> Result<(), UpdateError> {
        self.replacer.ready()?;
        let http = self.http(DOWNLOAD_TIMEOUT);
        let keys = trusted_keys();
        let job = DownloadJob {
            http: &*http,
            offer,
            keys: &keys,
            folder: &self.downloads,
        };
        let watch = Watch {
            limits: Limits::default(),
            cancel,
        };
        let file = download(job, watch, progress)?;
        Ok(install(file, &*self.replacer, cancel)?)
    }

    /// Waits for what came of an update handed to the system.
    ///
    /// # Errors
    /// [`InstallError`] when the person declined it or the system refused it.
    pub fn outcome(&self) -> Result<(), InstallError> {
        self.replacer.outcome()
    }

    /// Starts the new version, or the installer that puts it in place, as this copy closes. When the installer can't be
    /// started, this version starts again instead and says so.
    ///
    /// # Errors
    /// The system's reason when nothing could be started.
    pub fn restart(&self) -> io::Result<()> {
        let started = self.replacer.restart(&self.program, &[]);
        let Err(error) = started else { return Ok(()) };
        if !self.replacer.installs_on_restart() {
            return Err(error);
        }
        tracing::error!(target: LOG, %error, "the installer could not be started; this version opens again");
        launch_detached(&self.program, &[])
    }

    /// The installer an earlier run started on its way out, when it stopped before it finished. Told once. It may
    /// wait for a setup in its last moments.
    #[must_use]
    pub fn stopped_setup(&self) -> Option<PendingSetup> {
        let home = self.program.parent().unwrap_or_else(|| Path::new(""));
        setup::failed_setup(&self.downloads, home, &self.version)
    }

    /// Clears what earlier updates left behind, and brings the installed-app record to this version.
    pub fn tidy(&self) {
        let deleted = clean_leftovers(&self.downloads, SystemTime::now());
        if deleted > 0 {
            tracing::info!(target: LOG, deleted, "old update downloads deleted");
        }
        // on Android the program is the system's own, with nothing of ours beside it
        let ours = matches!(self.build, Build::Release(_)) && !cfg!(target_os = "android");
        let Some(folder) = self.program.parent().filter(|_| ours) else {
            return;
        };
        remove_leftovers(&self.program);
        match sync_registration(&WindowsRecord::per_user(), folder, &|| Ok(self.version.clone())) {
            Ok(outcome) => tracing::debug!(target: LOG, ?outcome, "installed-app record"),
            Err(error) => tracing::warn!(target: LOG, %error, "installed-app record not updated"),
        }
    }

    /// A client whose whole request takes at most `total`. Only a debug override's local server may be plain HTTP.
    fn http(&self, total: Duration) -> Arc<dyn HttpClient> {
        Arc::new(UreqHttp::new(&HttpOptions {
            user_agent: format!("{}/{}", crate::APP_DISPLAY, self.version),
            connect_timeout: CONNECT_TIMEOUT,
            total_timeout: Some(total),
            https_only: !self.sources.overridden,
        }))
    }
}

fn program_path() -> PathBuf {
    std::env::current_exe().unwrap_or_else(|error| {
        tracing::warn!(target: LOG, %error, "the program's own path is unknown; updates are refused");
        PathBuf::new()
    })
}

/// The folder for files that may be lost: a download that can't be written there says so.
fn cache_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    return android::cache_dir().unwrap_or_else(|error| {
        tracing::warn!(target: LOG, %error, "Android gave no cache folder");
        std::env::temp_dir()
    });
    #[cfg(not(target_os = "android"))]
    std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_CACHE_HOME"))
        .map_or_else(std::env::temp_dir, PathBuf::from)
        .join("Breren")
        .join("selkar")
}

/// Whom this copy was installed for; `None` for a portable one.
fn whose_copy(program: &Path) -> Option<InstalledFor> {
    installed_for(
        program.parent()?,
        &WindowsRecord::per_user(),
        &WindowsRecord::all_users(),
    )
}

#[cfg(target_os = "android")]
fn replacer(
    _scratch: Option<PathBuf>,
    _installed: Option<InstalledFor>,
    _program: &Path,
    _downloads: &Path,
) -> Arc<dyn Replacer> {
    Arc::new(android::HandOver)
}

/// The scratch file in tests, the installer for an installed copy, else the program's own swap.
#[cfg(not(target_os = "android"))]
fn replacer(
    scratch: Option<PathBuf>,
    installed: Option<InstalledFor>,
    program: &Path,
    downloads: &Path,
) -> Arc<dyn Replacer> {
    let program = program.to_owned();
    match (scratch, installed) {
        (Some(target), _) => Arc::new(swap::MoveOnto { target }),
        (None, Some(whom)) => Arc::new(setup::RunSetup::new(program, whom, downloads.to_owned())),
        (None, None) => Arc::new(swap::SelfReplace { program }),
    }
}
