<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:14.408173
+ Revised: 	2026/12/24 16:05:15.107165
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
- **Desktop and Android** ask `SELKAR_API_URL`, read when the app is built; without it, `http://127.0.0.1:8000`.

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
app builds and works, with no pushes.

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
│   ├── platform/locale         the language the device asks for
│   ├── platform/notices        the computer's notifications, and pushes on Android
│   ├── ui/shared               the theme and the controls
│   ├── ui/home                 the first screen, until the server answers
│   ├── ui/account              signing in and up, your account
│   ├── ui/buying               finding preorders, signing up, your sign-ups
│   ├── ui/selling              your shop, its preorders, sharing out
│   ├── ui/admin                approving shops, setting account types
│   ├── ui/notices              the bell, the list, and what shows outside the app
│   └── ui/workspace            the shell that places the screens
├── contract/                   copies of the backend's answers, for the tests
├── vendor/dioxus-desktop       a patched copy (PATCHED.md says why)
├── packaging/                  ci.sh, and Android's manifest, activity and linker
├── tests/                      the app on the web and on Android
└── docs/
```

A new language is one more `Strings` in `crates/model/i18n`; a missing text doesn't compile.
