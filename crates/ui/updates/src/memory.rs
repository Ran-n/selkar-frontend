/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:43.915249
+ Revised: 	2026/12/24 18:12:32.571153
*/

//! What the updater remembers on this device.

use std::path::PathBuf;

use semver::Version;
use serde::{Deserialize, Serialize};

const FILE: &str = "updates.json";

/// The updater's own settings and marks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Memory {
    /// Whether it checks by itself, once a day.
    pub automatic: bool,
    /// The last check that got an answer, in Unix seconds.
    pub checked_at: Option<i64>,
    /// The newest version the forges had then, when it was newer than the one running.
    pub newest: Option<Version>,
    /// The version the person passed over.
    pub skipped: Option<Version>,
    /// The version that ran last.
    pub ran: Option<Version>,
}

impl Default for Memory {
    fn default() -> Self {
        Self {
            automatic: true,
            checked_at: None,
            newest: None,
            skipped: None,
            ran: None,
        }
    }
}

impl Memory {
    /// What the device remembers; a missing or unreadable file remembers nothing.
    pub fn read() -> Self {
        let text = file().and_then(|file| std::fs::read_to_string(file).ok());
        text.map_or_else(Self::default, |text| Self::parse(&text))
    }

    fn parse(text: &str) -> Self {
        serde_json::from_str(text).unwrap_or_else(|err| {
            tracing::warn!(%err, "what the updater remembered could not be read");
            Self::default()
        })
    }

    /// Keeps it. Losing it only means one check more, so a failure is logged and nothing else.
    pub fn save(&self) {
        let Some(file) = file() else { return };
        let folder = file.parent().map_or(Ok(()), std::fs::create_dir_all);
        let text = serde_json::to_string(self).unwrap_or_default();
        if let Err(err) = folder.and_then(|()| std::fs::write(&file, text)) {
            tracing::warn!(%err, "what the updater remembers could not be kept");
        }
    }

    /// The version the last check found, when `running` is still older. The offer itself, with its files, is lost at the
    /// app's end, so a known one is worth asking for again.
    pub fn waiting(&self, running: &Version) -> Option<&Version> {
        self.newest.as_ref().filter(|newest| *newest > running)
    }

    /// The version waiting, when the person passed it over.
    pub fn passed_over(&self, running: &Version) -> Option<&Version> {
        self.waiting(running)
            .filter(|newest| self.skipped.as_ref().is_some_and(|skipped| *newest <= skipped))
    }

    /// Marks `version` as the one that ran last; answers whether an older one ran before.
    pub fn runs(&mut self, version: &Version) -> bool {
        let older = self.ran.as_ref().is_some_and(|ran| ran < version);
        self.ran = Some(version.clone());
        older
    }
}

fn file() -> Option<PathBuf> {
    selkar_paths::data_dir().ok().map(|dir| dir.join(FILE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_survives_and_a_bad_file_remembers_nothing() {
        let memory = Memory {
            automatic: false,
            checked_at: Some(7),
            newest: Some(Version::new(1, 3, 0)),
            skipped: Some(Version::new(1, 2, 3)),
            ran: None,
        };
        let text = serde_json::to_string(&memory).expect("json");
        assert_eq!(Memory::parse(&text), memory);
        assert_eq!(Memory::parse("{\"skipped\":\"no version\"}"), Memory::default());
        assert!(Memory::parse("{}").automatic);
    }

    #[test]
    fn a_version_found_waits_until_it_runs() {
        let memory = Memory {
            newest: Some(Version::new(0, 2, 0)),
            ..Memory::default()
        };
        assert_eq!(memory.waiting(&Version::new(0, 1, 0)), Some(&Version::new(0, 2, 0)));
        assert_eq!(memory.waiting(&Version::new(0, 2, 0)), None);
    }

    #[test]
    fn a_version_passed_over_is_told_apart_from_a_newer_one() {
        let running = Version::new(0, 1, 0);
        let mut memory = Memory {
            newest: Some(Version::new(0, 2, 0)),
            skipped: Some(Version::new(0, 2, 0)),
            ..Memory::default()
        };
        assert_eq!(memory.passed_over(&running), Some(&Version::new(0, 2, 0)));
        memory.newest = Some(Version::new(0, 3, 0));
        assert_eq!(memory.passed_over(&running), None);
    }

    #[test]
    fn only_a_newer_version_is_an_update() {
        let mut memory = Memory::default();
        assert!(!memory.runs(&Version::new(0, 1, 0)), "the first start");
        assert!(!memory.runs(&Version::new(0, 1, 0)));
        assert!(memory.runs(&Version::new(0, 2, 0)));
        assert!(!memory.runs(&Version::new(0, 1, 0)), "an older one put back");
    }
}
