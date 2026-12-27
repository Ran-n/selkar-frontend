/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:38.806125
+ Revised: 	2026/12/27 01:24:15.841105
*/

//! Which build this is, and the one definition of every release file's name.

use semver::Version;

use crate::debug;

/// The program's file name stem and the prefix of every release file.
pub const APP: &str = "selkar";
/// The name shown to people.
pub const APP_DISPLAY: &str = "Selkar";

/// An Android processor type with its own APK.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Abi {
    /// 64-bit ARM: nearly every phone.
    Arm64,
    /// 32-bit ARM.
    Armv7,
    /// x86-64: emulators and a few tablets.
    X86_64,
}

impl Abi {
    /// Android's name for it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Arm64 => "arm64-v8a",
            Self::Armv7 => "armeabi-v7a",
            Self::X86_64 => "x86_64",
        }
    }
}

/// A platform whose release build updates itself. The web build doesn't: the site serves the newest one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Target {
    /// Windows on x86-64.
    Windows,
    /// Android on one processor type.
    Android(Abi),
}

impl Target {
    /// Every target; the release builds each.
    pub const ALL: [Self; 4] = [
        Self::Windows,
        Self::Android(Abi::Arm64),
        Self::Android(Abi::Armv7),
        Self::Android(Abi::X86_64),
    ];

    /// Its name in `SELKAR_RELEASE_TARGET`.
    #[must_use]
    pub fn key(self) -> String {
        match self {
            Self::Windows => "windows-x86_64".to_owned(),
            Self::Android(abi) => format!("android-{}", abi.name()),
        }
    }

    /// The target called `key`.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|target| target.key() == key)
    }
}

/// The form a copy updates from. Android has one form only, its APK.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// One file that runs from wherever it is put.
    Portable,
    /// The installer.
    Setup,
}

/// A file every release carries, each with its `.b3` and `.minisig`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseFile {
    /// What a target's copies update from.
    Update(Target, Form),
    /// The APK for every processor type.
    AndroidUniversal,
    /// The web app, to be served from any host.
    Web,
}

impl ReleaseFile {
    /// Every release file, in the order a release lists them.
    pub const ALL: [Self; 7] = [
        Self::Update(Target::Windows, Form::Setup),
        Self::Update(Target::Windows, Form::Portable),
        Self::AndroidUniversal,
        Self::Update(Target::Android(Abi::Arm64), Form::Portable),
        Self::Update(Target::Android(Abi::Armv7), Form::Portable),
        Self::Update(Target::Android(Abi::X86_64), Form::Portable),
        Self::Web,
    ];

    /// Its file name in the release of `version`.
    #[must_use]
    pub fn name(self, version: &Version) -> String {
        match self {
            Self::Update(target, form) => asset_name(version, target, form),
            Self::AndroidUniversal => format!("{APP}-{version}-android-universal.apk"),
            Self::Web => format!("{APP}-{version}-web.zip"),
        }
    }
}

/// The name of the file a copy of `target` in `form` updates from.
#[must_use]
pub fn asset_name(version: &Version, target: Target, form: Form) -> String {
    let stem = format!("{APP}-{version}-{}", target.key());
    match (target, form) {
        (Target::Android(_), _) => format!("{stem}.apk"),
        (Target::Windows, Form::Portable) => format!("{stem}-portable.exe"),
        (Target::Windows, Form::Setup) => format!("{stem}-setup.exe"),
    }
}

/// The name of `asset`'s BLAKE3 checksum.
#[must_use]
pub fn checksum_name(asset: &str) -> String {
    format!("{asset}.b3")
}

/// The name of `asset`'s signature.
#[must_use]
pub fn signature_name(asset: &str) -> String {
    format!("{asset}.minisig")
}

/// A release build knows its target; anything else was built from source and never updates itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Build {
    /// Built by the release, for this target.
    Release(Target),
    /// Built for Google Play, which updates it itself and forbids it to.
    Store,
    /// Built by hand.
    Source,
}

/// The target of the build for Google Play (packaging/android/build.py).
pub const STORE_KEY: &str = "android-play";

/// This program's build: the target compiled in by the release (or, in a debug build, the tests' override).
#[must_use]
pub fn build() -> Build {
    let overridden = debug::value(debug::TARGET_VAR);
    build_from(overridden.as_deref().or(option_env!("SELKAR_RELEASE_TARGET")))
}

/// The build a target value describes; an unknown value is logged and means a build from source.
#[must_use]
pub fn build_from(value: Option<&str>) -> Build {
    let Some(key) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Build::Source;
    };
    if key == STORE_KEY {
        return Build::Store;
    }
    Target::from_key(key).map_or_else(
        || {
            tracing::warn!(target: "selkar::update", key, "unknown release target; treating this as a build from source");
            Build::Source
        },
        Build::Release,
    )
}

/// The version this copy runs: the workspace's, or the `SELKAR_TEST_VERSION` a debug build was compiled with, for the
/// update tests.
#[must_use]
pub fn current_version() -> Version {
    let tested = option_env!("SELKAR_TEST_VERSION").filter(|_| cfg!(debug_assertions));
    tested
        .and_then(|version| Version::parse(version).ok())
        .or_else(|| Version::parse(env!("CARGO_PKG_VERSION")).ok())
        .unwrap_or(Version::new(0, 0, 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_release_file_has_its_own_name() {
        let version = Version::new(1, 2, 3);
        let names: Vec<_> = ReleaseFile::ALL.iter().map(|file| file.name(&version)).collect();
        assert_eq!(
            names,
            [
                "selkar-1.2.3-windows-x86_64-setup.exe",
                "selkar-1.2.3-windows-x86_64-portable.exe",
                "selkar-1.2.3-android-universal.apk",
                "selkar-1.2.3-android-arm64-v8a.apk",
                "selkar-1.2.3-android-armeabi-v7a.apk",
                "selkar-1.2.3-android-x86_64.apk",
                "selkar-1.2.3-web.zip",
            ]
        );
    }

    #[test]
    fn only_a_known_target_is_a_release_build() {
        assert_eq!(build_from(None), Build::Source);
        assert_eq!(build_from(Some("")), Build::Source);
        assert_eq!(build_from(Some("android-play")), Build::Store);
        assert_eq!(build_from(Some("plan9-mips")), Build::Source);
        for target in Target::ALL {
            assert_eq!(build_from(Some(&target.key())), Build::Release(target));
        }
    }
}
