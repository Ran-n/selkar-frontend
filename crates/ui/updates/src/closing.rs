/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:42.517770
+ Revised: 	2026/12/24 17:23:38.011839
*/

//! The app's end: a download under way is stopped and its file deleted, and an update already made is started.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use selkar_updater::Updater;

/// How long the end waits for a download to stop and delete its file.
const PATIENCE: Duration = Duration::from_secs(5);

/// What the app's end has to do.
#[derive(Default)]
struct Ending {
    close: Option<fn()>,
    download: Option<(Arc<AtomicBool>, JoinHandle<()>)>,
    updated: Option<Arc<Updater>>,
}

static ENDING: Mutex<Ending> = Mutex::new(Ending {
    close: None,
    download: None,
    updated: None,
});

fn ending<T>(change: impl FnOnce(&mut Ending) -> T) -> T {
    change(&mut ENDING.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Says how to close the app's window, for a restart. Call it once, before the app starts.
pub fn close_with(close: fn()) {
    ending(|e| e.close = Some(close));
}

/// The download under way, and what stops it.
pub(crate) fn downloads(cancel: Arc<AtomicBool>, thread: JoinHandle<()>) {
    ending(|e| e.download = Some((cancel, thread)));
}

/// An update is in place: it starts when this copy ends.
pub(crate) fn starts_next(updater: Arc<Updater>) {
    ending(|e| e.updated = Some(updater));
}

/// Closes the window, so that the update starts now.
pub(crate) fn restart() {
    if let Some(close) = ending(|e| e.close) {
        close();
    }
}

/// Ends the updater's work. Call it when the window has closed, as the last thing the app does.
pub fn closed() {
    let (download, updated) = ending(|e| (e.download.take(), e.updated.take()));
    if let Some((cancel, thread)) = download {
        cancel.store(true, Ordering::SeqCst);
        let until = Instant::now() + PATIENCE;
        while !thread.is_finished() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    if let Some(Err(err)) = updated.map(|updater| updater.restart()) {
        tracing::error!(%err, "the new version could not be started");
    }
}
