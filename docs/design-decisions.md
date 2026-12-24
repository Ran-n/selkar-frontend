<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:14.100978
+ Revised: 	2026/12/24 16:57:32.931039
-->

# Design decisions

[README](../README.md) · [User guide](user-guide.md) · [Development guide](development.md) · **Design decisions** · [The name](name.md)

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

## Remembered choices live in the page's storage

The app is a page on every platform, so one mechanism, `localStorage`, keeps filters, searches and the last screen
everywhere. Nothing secret goes in it.

## The app counts units before the server does

While a vendor shares out units, the app says at once when they don't fit, with the same rule as the server. The server
still decides: if a priority account signed up meanwhile, it refuses and the screen loads again.

## Times are the device's

The server keeps UTC. The app shows and reads times in the device's time zone (`jiff`, which carries its own zone data
for the web).

## The app looks for news less and less while there is none

What others do can't be foreseen, but it comes in bursts, as when a shop shares out units and then orders them. So the
app looks 30 seconds after something new, and doubles the wait up to 5 minutes while nothing comes
(`next_look` in `crates/model/notifications`). The page's own clock waits, so a phone with the app in the background
asks for nothing; coming back to the app looks at once.

## Android writes a push's words itself

A push carries only what happened, and arrives when the Rust side isn't running. At each start the app gives Android
the words for every kind in the person's language, so the texts still live only in `crates/model/i18n`. A
push names its account, and only those of whoever is signed in are shown; signing out also takes away the ones on screen. Firebase's
project is set at run time, because `dx` makes the Android project again at each build and leaves no place for its
settings file.

## Android asks to notify once there is something to tell

The question comes with the first sign-up or application for a shop, not at the first start, when nobody knows yet what
it would be for.
