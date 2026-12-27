/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:45.860805
+ Revised: 	2026/12/27 01:24:16.126524
*/

//! The updater at work: when it checks, what it found, and the way from the offer to the restart. The checks and the
//! downloads run on threads of their own.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use dioxus::{core::spawn_forever, prelude::*};
use futures_channel::{mpsc, oneshot};
use futures_util::StreamExt;
use selkar_ui_shared::{SignedIn, use_signed_in};
use selkar_updater::{
    Build, Checked, DownloadError, FIRST_CHECK_DELAY, InstallError, Offer, PendingSetup, Progress, Status, UpdateError,
    Updater, next_check_at,
};
use semver::Version;

use crate::closing;
use crate::memory::Memory;

/// The word `MainActivity.kt` answers when Android wants a permission before it installs.
const ALLOW: &str = "allow";

/// What the updater is doing.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Stage {
    Idle,
    Checking,
    Downloading(Version, Option<Progress>),
    /// In place; it starts when this copy closes.
    Ready(Version),
}

/// Something to tell once.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Note {
    /// This start is the first of a new version.
    Updated,
    /// Android has the update, and asks the person.
    Handed,
    /// Android wants a permission first.
    Allow,
    /// The update couldn't be made: the version, its page and why.
    Failed(Version, String, UpdateError),
    /// The installer started on the way out never finished.
    Stopped(PendingSetup),
}

/// The updater's state. Copying it copies the handles.
#[derive(Clone, Copy)]
pub(crate) struct Updates {
    updater: CopyValue<Arc<Updater>>,
    cancel: CopyValue<Arc<AtomicBool>>,
    pub memory: Signal<Memory>,
    pub stage: Signal<Stage>,
    /// The last answer.
    pub found: Signal<Option<Status>>,
    /// Why the last check failed, until one is answered.
    pub trouble: Signal<Option<Status>>,
    pub note: Signal<Option<Note>>,
    /// The version whose message was hidden, until the next start.
    pub hidden: Signal<Option<Version>>,
    /// How this run's last check ended.
    checked: Signal<Option<Checked>>,
    started_at: i64,
    signed_in: Signal<SignedIn>,
}

/// How often it is seen whether a check is due, once the first one is made.
const TICK: Duration = Duration::from_secs(30);

/// Starts the updater: call it once, at the app's root, where the sign-in is known.
pub fn use_updates() {
    let signed_in = use_signed_in();
    let updates = use_context_provider(|| Updates::begin(signed_in));
    use_hook(|| updates.tell_stopped());
    use_future(move || async move {
        let mut pause = FIRST_CHECK_DELAY;
        while wait(pause).await {
            if updates.is_due(now_unix()) {
                updates.check(updates.passed_over());
            }
            pause = TICK;
        }
    });
}

/// Waits for the next look, on the page's own clock. `false` where there is no page.
async fn wait(time: Duration) -> bool {
    let script = format!(
        "await new Promise((done) => setTimeout(done, {})); return true;",
        time.as_millis()
    );
    document::eval(&script).join::<bool>().await.unwrap_or(false)
}

fn now_unix() -> i64 {
    jiff::Timestamp::now().as_second()
}

impl Updates {
    pub fn get() -> Self {
        use_context()
    }

    fn begin(signed_in: Signal<SignedIn>) -> Self {
        let updater = Arc::new(Updater::of_this_copy());
        let mut memory = Memory::read();
        let is_new = memory.runs(updater.version());
        memory.save();
        let tidier = updater.clone();
        if let Err(err) = named("selkar-update-tidy").spawn(move || tidier.tidy()) {
            tracing::warn!(%err, "nothing tidied");
        }
        Self {
            updater: CopyValue::new(updater),
            cancel: CopyValue::default(),
            memory: Signal::new(memory),
            stage: Signal::new(Stage::Idle),
            found: Signal::new(None),
            trouble: Signal::new(None),
            note: Signal::new(is_new.then_some(Note::Updated)),
            hidden: Signal::new(None),
            checked: Signal::new(None),
            started_at: now_unix(),
            signed_in,
        }
    }

    /// Says so when the setup an earlier run started has stopped. A setup in its last moments is waited for, on a thread.
    fn tell_stopped(mut self) {
        let updater = self.updater.peek().clone();
        spawn_forever(async move {
            let (done, stopped) = oneshot::channel();
            // nobody waits for it once the app closes
            let started = named("selkar-update-stopped").spawn(move || drop(done.send(updater.stopped_setup())));
            if let Err(err) = started {
                tracing::error!(%err, "whether a setup stopped can't be asked");
            } else if let Ok(Some(setup)) = stopped.await {
                self.note.set(Some(Note::Stopped(setup)));
            }
        });
    }

    /// Whether this copy updates itself.
    pub fn is_release(&self) -> bool {
        matches!(self.updater.peek().build(), Build::Release(_))
    }

    /// Whether a store updates this copy, so the app says nothing about updates.
    pub fn is_the_stores(&self) -> bool {
        self.updater.peek().build() == Build::Store
    }

    /// The version running.
    pub fn version(&self) -> Version {
        self.updater.peek().version().clone()
    }

    /// The new version on offer.
    pub fn offer(&self) -> Option<Offer> {
        match &*self.found.read() {
            Some(Status::Available(offer)) => Some((**offer).clone()),
            _ => None,
        }
    }

    /// Whether the settings can be opened. Before the sign-in they can't, so there the app checks and offers whatever was
    /// chosen in them: somebody whose app is too old to sign in has no other way to update it.
    fn has_settings(&self) -> bool {
        matches!(*self.signed_in.read(), SignedIn::As(_))
    }

    /// The version not to offer.
    pub fn passed_over(&self) -> Option<Version> {
        self.memory.read().skipped.clone().filter(|_| self.has_settings())
    }

    fn is_due(&self, now: i64) -> bool {
        let is_wanted = self.memory.peek().automatic || !self.has_settings();
        is_wanted && now >= next_check_at(self.started_at, *self.checked.peek(), now)
    }

    /// Asks both forges, unless something is under way.
    pub fn check(mut self, skipped: Option<Version>) {
        if !self.is_release() || *self.stage.peek() != Stage::Idle {
            return;
        }
        self.stage.set(Stage::Checking);
        let updater = self.updater.peek().clone();
        spawn_forever(async move {
            let (done, answer) = oneshot::channel();
            let started = named("selkar-update").spawn(move || {
                // nobody waits for it once the app closes
                drop(done.send(updater.check(skipped.as_ref())));
            });
            if let Err(err) = started {
                tracing::error!(%err, "the check could not be started");
            }
            // a thread that died answers nothing: that is a failed check
            self.answered(answer.await.unwrap_or(Status::Failed(Vec::new())));
        });
    }

    fn answered(mut self, status: Status) {
        self.stage.set(Stage::Idle);
        let now = now_unix();
        if matches!(status, Status::Failed(_)) {
            // what the last answer said stays: an offer already known is still there
            self.checked.set(Some(Checked::Unsettled(now)));
            self.trouble.set(Some(status));
            return;
        }
        // a release still without this system's file may be half way up: asked again as after a failure
        let is_partial = matches!(status, Status::NoBuild(_));
        let checked = if is_partial {
            Checked::Unsettled
        } else {
            Checked::Answered
        };
        self.checked.set(Some(checked(now)));
        let newest = match &status {
            Status::Available(offer) => Some(offer.release.version.clone()),
            Status::NoBuild(version) | Status::Skipped(version) => Some(version.clone()),
            Status::SourceBuild | Status::UpToDate | Status::Failed(_) => None,
        };
        self.remember(|memory| {
            memory.checked_at = Some(now);
            memory.newest = newest;
        });
        self.trouble.set(None);
        self.found.set(Some(status));
    }

    /// Changes what the device remembers.
    pub fn remember(mut self, change: impl FnOnce(&mut Memory)) {
        change(&mut self.memory.write());
        self.memory.peek().save();
    }

    /// Passes over the version on offer, until there is a newer one.
    pub fn skip(mut self) {
        if let Some(offer) = self.offer() {
            let version = offer.release.version;
            self.remember(|memory| memory.skipped = Some(version.clone()));
            self.found.set(Some(Status::Skipped(version)));
        }
    }

    /// Offers the version passed over again.
    pub fn unskip(self) {
        self.remember(|memory| memory.skipped = None);
        self.check(None);
    }

    /// Stops the download.
    pub fn stop(&self) {
        self.cancel.peek().store(true, Ordering::SeqCst);
    }

    /// Downloads the version on offer and puts it in place, then starts it.
    pub fn update(mut self) {
        let Some(offer) = self.offer().filter(|_| *self.stage.peek() == Stage::Idle) else {
            return;
        };
        let version = offer.release.version.clone();
        self.note.set(None);
        self.stage.set(Stage::Downloading(version.clone(), None));
        spawn_forever(async move {
            let made = self.fetch(offer.clone()).await;
            self.stage.set(Stage::Idle);
            match made {
                Ok(()) if cfg!(target_os = "android") => self.hand_over(version, offer.release.page).await,
                Ok(()) => self.put_in_place(version),
                // the person stopped it, or said no to the administrator's prompt: the offer stays
                Err(
                    UpdateError::Download(DownloadError::Cancelled)
                    | UpdateError::Install(InstallError::Cancelled | InstallError::NoPermission),
                ) => {}
                Err(UpdateError::Install(InstallError::Replace(why))) if why == ALLOW => {
                    self.note.set(Some(Note::Allow));
                }
                Err(err) => {
                    tracing::error!(%err, "the update could not be made");
                    self.note.set(Some(Note::Failed(version, offer.release.page, err)));
                }
            }
        });
    }

    /// Android has the update and asks the person: waits for what comes of it. A success ends this process.
    async fn hand_over(mut self, version: Version, page: String) {
        self.note.set(Some(Note::Handed));
        let updater = self.updater.peek().clone();
        let (done, result) = oneshot::channel();
        // nobody waits for it once the app closes
        let started = named("selkar-update-answer").spawn(move || drop(done.send(updater.outcome())));
        if let Err(err) = started {
            tracing::error!(%err, "Android's answer can't be waited for");
            return;
        }
        match result.await {
            Ok(Err(InstallError::Cancelled)) if *self.note.peek() == Some(Note::Handed) => self.note.set(None),
            Ok(Ok(()) | Err(InstallError::Cancelled)) | Err(_) => {}
            Ok(Err(err)) => self.note.set(Some(Note::Failed(version, page, err.into()))),
        }
    }

    fn put_in_place(mut self, version: Version) {
        closing::starts_next(self.updater.peek().clone());
        self.stage.set(Stage::Ready(version));
        closing::restart();
    }

    async fn fetch(mut self, offer: Offer) -> Result<(), UpdateError> {
        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel.set(cancel.clone());
        let updater = self.updater.peek().clone();
        let (tell, mut steps) = mpsc::unbounded();
        let (done, result) = oneshot::channel();
        let version = offer.release.version.clone();
        let stop = cancel.clone();
        let thread = named("selkar-update-download").spawn(move || {
            // the app is closing when nobody listens; the cancel flag stops the work then
            let mut progress = |step| drop(tell.unbounded_send(step));
            drop(done.send(updater.update(&offer, &stop, &mut progress)));
        });
        match thread {
            Ok(thread) => closing::downloads(cancel, thread),
            Err(err) => return Err(DownloadError::Disk(err.to_string()).into()),
        }
        while let Some(step) = steps.next().await {
            self.stage.set(Stage::Downloading(version.clone(), Some(step)));
        }
        result.await.unwrap_or(Err(DownloadError::Interrupted.into()))
    }
}

fn named(name: &str) -> std::thread::Builder {
    std::thread::Builder::new().name(name.to_owned())
}
