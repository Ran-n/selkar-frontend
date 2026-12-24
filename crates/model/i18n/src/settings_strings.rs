/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 17:08:48.456741
+ Revised: 	2026/12/24 17:23:29.401400
*/

//! The texts of the settings.

/// What is chosen for this device, and who made the app.
#[derive(Debug, PartialEq, Eq)]
pub struct SettingsStrings {
    /// The heading.
    pub settings: &'static str,
    /// The choice of language.
    pub language: &'static str,
    /// The language or the look of the device.
    pub as_system: &'static str,
    /// The choice of look.
    pub look: &'static str,
    /// Always light.
    pub light: &'static str,
    /// Always dark.
    pub dark: &'static str,
    /// The heading over who made it.
    pub about: &'static str,
    /// The version: its number.
    pub version: &'static str,
    /// In place of the kind of build, for one nobody released.
    pub from_source: &'static str,
    /// Who made it: the author.
    pub made_by: &'static str,
    /// The licence: its version.
    pub licence: &'static str,
    /// The code.
    pub source_code: &'static str,
    /// The published versions.
    pub releases: &'static str,
    /// The changelog.
    pub changelog: &'static str,
    /// Where to report a problem.
    pub report: &'static str,
    /// The licences of what the app is made of.
    pub third_party: &'static str,
    /// Where the file with them was saved.
    pub saved: &'static str,
    /// It couldn't be saved.
    pub not_saved: &'static str,
}
