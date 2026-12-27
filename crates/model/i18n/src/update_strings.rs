/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 17:08:48.545539
+ Revised: 	2026/12/27 01:24:15.711225
*/

//! The texts of the updater.

/// The updater: what the check found and the way to the new version. `{0}` and `{1}` mark values.
#[derive(Debug, PartialEq, Eq)]
pub struct UpdateStrings {
    /// The line in Settings.
    pub title: &'static str,
    /// A copy that never updates itself.
    pub source: &'static str,
    /// Nothing was asked yet.
    pub never: &'static str,
    /// A check is under way.
    pub checking: &'static str,
    /// Nothing newer: the time of the check.
    pub latest: &'static str,
    /// A newer version: its number.
    pub available: &'static str,
    /// A newer version without this system's file: its number.
    pub no_build: &'static str,
    /// A newer version the person passed over: its number.
    pub skipped: &'static str,
    /// The check failed: why.
    pub failed: &'static str,
    /// The switch of the checks at the start and while the app is open.
    pub automatic: &'static str,
    /// Checks now.
    pub check: &'static str,
    /// Offers a version passed over again: its number.
    pub unskip: &'static str,
    /// Downloads and starts the new version.
    pub update: &'static str,
    /// The same on a phone, where the system asks and installs.
    pub update_phone: &'static str,
    /// Passes over the version offered.
    pub skip: &'static str,
    /// Hides the message.
    pub hide: &'static str,
    /// The download: the version and how far it is.
    pub downloading: &'static str,
    /// The new version is being put in place.
    pub installing: &'static str,
    /// Stops the download.
    pub cancel: &'static str,
    /// In place, for when this copy closes: the version.
    pub waits: &'static str,
    /// Starts the new version now.
    pub restart: &'static str,
    /// Android has the update and asks.
    pub handed: &'static str,
    /// Android wants a permission first.
    pub allow: &'static str,
    /// The first start of a new version: its number.
    pub updated: &'static str,
    /// The download is damaged: the version.
    pub bad_sum: &'static str,
    /// The download isn't Selkar's: the version.
    pub bad_sign: &'static str,
    /// The download failed: the version and why.
    pub no_download: &'static str,
    /// The new version couldn't be put in place: its number.
    pub no_place: &'static str,
    /// The installer stopped half way: the version and its log.
    pub stopped: &'static str,
    /// Windows lacks the part that shows the app: what to do, in a window of its own, whose OK opens Microsoft's page.
    pub no_web_view: &'static str,
    /// Opens the release's page, to get it by hand.
    pub page: &'static str,
    /// Why it failed: too slow, no such server, no connection, an unusable answer, not secure, the server's number, the disk.
    pub reasons: [&'static str; 7],
}
