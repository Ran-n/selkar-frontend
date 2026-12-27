<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:14.408173
+ Revised: 	2026/12/27 01:24:16.234412
-->

# Development guide

[README](../README.md) · [User guide](user-guide.md) · **Development guide** · [Design decisions](design-decisions.md) · [The name](name.md)

## Get it

| Forge | HTTPS | SSH |
| --- | --- | --- |
| GitHub | `https://github.com/Ran-n/selkar-frontend.git` | `git@github.com:Ran-n/selkar-frontend.git` |
| GitLab | `https://gitlab.com/Ran-n/selkar-frontend.git` | `git@gitlab.com:Ran-n/selkar-frontend.git` |

You need Rust (`rust-toolchain.toml` pins the version), `dx` 0.7.10 and [uv](https://docs.astral.sh/uv/) for the Python
tests.

## Run

In `crates/app/selkar`: `dx serve --platform web` or `dx serve --platform desktop`, with the backend on
`127.0.0.1:8000`.

- **Web** asks its own address for `/api`; `dx` passes that on to the backend (`Dioxus.toml`).
- **Desktop and Android** ask `SELKAR_API_URL`, read when the app is built; without it, `http://127.0.0.1:8000` in a debug
  build and the public server in a release.
- `SELKAR_DATA_DIR` moves the app's files, so a try doesn't touch the installed app's. `cargo run` and the tests set it.

## Android

Set `ANDROID_HOME`, `NDK_HOME` and `JAVA_HOME`, then in `crates/app/selkar`:

```sh
SELKAR_API_URL=http://127.0.0.1:8768 dx build --platform android --target x86_64-linux-android
```

`aarch64-linux-android` is for a phone. To reach a backend on the computer, run
`adb -s <emulator> reverse tcp:8000 tcp:8000`.

- Permissions go in `packaging/android/AndroidManifest.xml`: `dx` ignores the ones in `Dioxus.toml` when it is given a
  manifest.
- On Windows, linking goes through `packaging/android/ndk_link.py`, because `dx` 0.7.10 writes paths clang misreads.

### Pushes

Android pushes need the Firebase project the backend sends with (its development guide says how to make one). Add an
Android app with the package `com.breren.selkar` to that project, download `google-services.json`, and give its path when
building:

```sh
SELKAR_GOOGLE_SERVICES=/path/to/google-services.json dx build --platform android --target aarch64-linux-android
```

Nothing in that file is secret, but it stays out of the repository because it belongs to one installation. Without it the
app builds and works, with no pushes, and never asks to notify. A release asks for the file; `SELKAR_NO_PUSHES=1` builds
its packages without.

## Test

`bash packaging/ci.sh` runs every check but Android's: ruff, format and Clippy, the tests with a line-coverage gate,
`cargo audit`, and the whole app in a real browser. Run it before every push to `main`. GitHub runs it for pull
requests, or by hand with `gh workflow run ci.yml --ref <branch>`.

- The line gate covers `model`, `platform/backend` and `platform/locale`. The screens and the system's stores can't be
  measured in unit tests; the two walks below go through them, and `.cargo/config.toml` says why.
- `contract/` holds copies of the backend's exact answers, which the tests of `platform/backend` use. Copy them again when
  they change there.
- `tests/web/walk.py` walks from no server to units collected, in both languages, light and dark, at phone and
  desktop size. `--shots DIR` keeps the pictures. A stand-in answers it (`tests/web/stand_in.py`); `--server URL` uses a
  real backend, which needs an account `admin@example.org` with the test's password, made an admin with
  `selkar-backend grant-admin admin@example.org`.
- `tests/desktop/letters.py` types quickly in the real Windows app and finds every letter there; `tests/desktop/update.py`
  and `tests/android/update.py` update the real app from a release served on this computer. The Windows one needs an
  administrator account: it also installs for everyone.
- `uv run --no-project --with playwright python tests/android/walk.py emulator-5554` uses the build above, made with any
  `google-services.json`, on an emulator without Google Play (it needs root to hand over a push). In both themes it
  signs in, follows a whole preorder in the app's web view, sends a push while the app is closed and opens it, and checks
  that the sign-in outlives the app and is kept encrypted. It refuses a real phone, and removes the app at the end.

## Layout

```
selkar-frontend/
├── crates/
│   ├── app/selkar              starts the app on each platform; Dioxus.toml
│   ├── model/accounts          accounts, shops, and what can go wrong
│   ├── model/connection        whether the server can be reached
│   ├── model/preorders         preorders, their form, and ways to share out units
│   ├── model/notifications     what people are told, where it leads, when to look for more
│   ├── model/i18n              every text, in every language
│   ├── platform/android        the bridge to the Android activity
│   ├── platform/backend        the server over HTTP, and the sign-in
│   ├── platform/credentials    the sign-in token in the system's store
│   ├── platform/desktop        what the updater needs from Windows, and opening files
│   ├── platform/device         the language and the look of this device
│   ├── platform/locale         the language the device asks for
│   ├── platform/network        the updater's HTTPS client
│   ├── platform/notices        the computer's notifications, and pushes on Android
│   ├── platform/paths          where the app keeps its files
│   ├── platform/updater        finding, proving and installing a new version
│   ├── tools/sign              selkar-sign: signs and checks release files
│   ├── tools/test-forge        a stand-in for GitHub and GitLab, for the tests
│   ├── ui/shared               the theme and the controls
│   ├── ui/home                 the first screen, until the server answers
│   ├── ui/account              signing in and up, your account
│   ├── ui/buying               finding preorders, signing up, your sign-ups
│   ├── ui/selling              your shop, its preorders, sharing out
│   ├── ui/admin                approving shops, setting account types
│   ├── ui/notices              the bell, the list, and what shows outside the app
│   ├── ui/settings             language, look, and About
│   ├── ui/updates              the updater's message and settings
│   └── ui/workspace            the shell that places the screens
├── contract/                   copies of the backend's answers, for the tests
├── vendor/                     patched copies of dependencies (each PATCHED.md says why)
├── packaging/                  ci.sh, the release scripts, the icon, and what each platform needs
├── tests/                      the app on the web and on Android
└── docs/
```

## Releases

A release has seven files, each with a BLAKE3 checksum (`.b3`) and a signature (`.minisig`) beside it. Their names come
from one place, `ReleaseFile` in `crates/platform/updater/src/target.rs`; `cargo run -p selkar-sign -- names` lists them.

| Made by | Files |
| --- | --- |
| The `release` workflow, on a tag | `…-windows-x86_64-setup.exe`, `…-windows-x86_64-portable.exe`, `…-web.zip` |
| The maintainer's computer | `…-android-universal.apk`, and one for each of `arm64-v8a`, `armeabi-v7a` and `x86_64` |
| The maintainer's computer, with `build.py --play` | `…-android-play.aab`, for Google Play alone: without the updater, never on a release. Selkar isn't on Play yet |

Running the workflow by hand on `main` rehearses it all but the draft. The scripts work the same on any Windows computer:

```sh
uv run --no-project --with blake3 python packaging/windows/build.py                    # needs Inno Setup 6
python packaging/windows/test_installer.py                                             # needs Selkar not installed, and administrator rights
uv run --no-project --with blake3 --with pillow python packaging/web/build.py
uv run --no-project --with playwright python tests/web/release.py
uv run --no-project --with blake3 --with pillow python packaging/android/build.py      # needs the keys below
```

`SELKAR_ANDROID_TEST_KEY=1` signs an Android package with the SDK's debug key, for a try on an emulator; naming a
processor (`… build.py x86_64`) builds only its package.

To release:

1. When a screen of the README changed, run `packaging/readme_pictures.py`. Set `version` in `Cargo.toml` and give the changelog's section its number and date. When a dependency changed, run
   `bash packaging/licences/make.sh`.
2. Run `bash packaging/ci.sh`, `tests/desktop/letters.py`, `tests/desktop/update.py`, `tests/android/walk.py` and
   `tests/android/update.py`, commit, and push the commit and the tag `vX.Y.Z` to every remote. The workflow builds and
   tries the Windows and web files, and drafts a release.
3. From the tag's checkout, build the Android packages. Install one over the last release on an emulator.
4. Download the draft's files into `dist/`. For each, run `b3sum --check` on its `.b3` and
   `gh attestation verify <file> -R Ran-n/selkar-frontend`: never sign one that fails.
5. `uv run --no-project --with blake3 python packaging/release_files.py sign dist/*.exe dist/*.apk dist/*.zip`
6. `python packaging/release_notes.py vX.Y.Z notes.md`, then
   `python packaging/publish.py --repo selkar-frontend --tag vX.Y.Z --title "Selkar X.Y.Z" --notes notes.md dist/*.exe dist/*.apk dist/*.zip`.
   GitHub's draft goes public once GitLab holds every file too: the app asks those two.
7. Put the web release on the server with the backend's `packaging/linux/deploy-site.sh`.

### Keys

None of them is ever in the repository or in CI. Their holder keeps them in `~/.release-keys`, encrypted to their GPG key:

- **The release key** signs every file of the app and of `selkar-backend`. The app carries its public half, and that of a
  backup key kept apart, for the day the first is lost.
- **The Android key** signs the packages. Android takes an update only from the key the app was installed with, so
  without it every phone would have to uninstall.

`selkar-google-services.json`, in the same folder, is the Firebase project of the public server (above, "Pushes"). There is
none yet, so the packages are built with `SELKAR_NO_PUSHES=1`.

A new language is one more `Strings` in `crates/model/i18n`; a missing text doesn't compile.
