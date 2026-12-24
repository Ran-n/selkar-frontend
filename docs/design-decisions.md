<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:14.100978
+ Revised: 	2026/12/24 12:22:14.100978
-->

# Design decisions

[README](../README.md) · [Development guide](development.md) · **Design decisions** · [The name](name.md)

## Dioxus 0.7.10 (checked 2026-12-24)

One code base for the web, Android and desktop. The version is pinned exactly, because `dx` and the crate must match.
`vendor/dioxus-desktop` replaces its window crates with newer ones, since the original ones carry security advisories.

## Layers are crates

`app` depends on everything; `ui` on `model` and `platform`; `platform` on `model`; `model` only on `model`. A component
draws from the signals it reads and never changes another component's state.

## Platforms: web, Android and desktop (2026-12-24)

No iOS app; people with an iPhone use the web version.

## The web app shares the server's origin

It asks its own address for `/api`, and the site passes that on. The sign-in cookie can then be `SameSite=Strict`, out
of reach of scripts, and no cross-origin rules are needed.

## Colours are roles

`crates/ui/shared/assets/theme.css` names each colour by its job and gives it a light and a dark value that follows the
device. The browser test checks that every text has a contrast of at least 4.5:1 in both.

## Where the sign-in is kept

| Platform | Where | Why |
| --- | --- | --- |
| Windows, macOS, Linux | The system's credential store (`keyring`) | Other people on the computer can't read it |
| Android | Encrypted with a key of the Android Keystore | The key never leaves the phone, and backups are off |
| Web | A cookie the server sets | Scripts can't read it |

It is never in a plain file. When a store fails, the app logs it and goes on; the person signs in again next time.

## Errors are the app's own words

The server answers with a code, and the app says it in the person's language, with what to do next. The browser's own
form checks are off, because they speak the browser's language.
