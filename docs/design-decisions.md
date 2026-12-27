<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:14.100978
+ Revised: 	2026/12/27 01:24:16.206715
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

`crates/ui/shared/assets/theme.css` names each colour by its job and gives it a light value, and `dark.css` a dark one; which
holds follows the device, or the look the person chose. The browser test checks that every text has a contrast of at least 4.5:1 in both.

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

## The language and the look belong to the device

They are kept in a file beside the app's data (on the web, in the page's storage) and read before the first frame, so
the app never changes its look or language after it is drawn. (Android's own start screen follows the system: the app
isn't running yet.) They hold before anyone signs in, so they can't belong to an account.

## The updater proves a file before it asks for it

A release goes out on GitHub and GitLab, and the app asks both two seconds after it opens, and every
hour while it stays open, so a new version is said at once instead of a day late. The new file's BLAKE3 sum and version are
signed (Ed25519, in minisign's format) and checked before the first byte is downloaded, then the file against them. The
app carries two public keys, so losing one doesn't strand anyone. An installed copy runs the new installer, a portable
one swaps its program, and Android's own installer asks the person. The web has no updater, since its site serves the
newest one.

The Windows installer proposes everyone on the computer (2026-12-24), and one person alone is still offered. A copy for
everyone sits in Program Files, which the app can't write to. So it runs itself once as an administrator, and that run
trusts nothing it is told: it reads the new installer once, checks its signature, writes the checked bytes beside the
program and starts them. All it writes stays there, the installer's temporary files too, never in the person's own folders,
where another program could put something else in its place. Windows asks while the app is still open, so a no changes nothing. When an
administrator's own account answers for somebody else, the app isn't opened again afterwards: it would open as theirs.
A copy for one person never asks.

An open copy says so to every session of the computer, because one person's update or uninstall would otherwise break the
copy another person has open.

It asks from the computer's own address, without a proxy: the requests say only the app's name and version, and the checks
can be turned off. Before the sign-in, where there are no settings, it checks anyway and offers a skipped version too: an app
too old for the server has no other way to be updated.

Google Play updates its apps itself and forbids them to, so its bundle is built apart (`build.py --play`): the program
knows it is the store's, says nothing about updates, and doesn't ask for the permission to install.

## No licence key

The other apps of the publisher ask for one. This one doesn't, from shops or buyers (2026-12-24): people sign up here to
buy from somebody else.

## Windows and Android have packages; Linux, macOS and iOS don't yet

Nobody has tried it on a Linux or a Mac desktop, so none is published; it builds from source there. The web app covers
them, and iPhones.

## The shop chooses the way, and the server the shares

With too few units somebody loses, and only the shop knows which loss is better: some people with all they asked for, or
more people with less. So it chooses one of those two ways, and the server works out who gets how many (its
`docs/design-decisions.md` says how). The app shows the result and doesn't foresee it, because it can't: what it depends on
includes things that shops aren't told.

What the app says about it has to be true. It never says that units go in the order people signed up, and the shop's list
of people is in order of name, without times. A limit is what each person gets "at first", because units that are left
are still given.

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

## The first screen is one quiet column

Before the sign-in there is only the cart, the name, one line and the form, because what the app does is better read in
the user guide than around a form. Only the language can be changed there, from its flag in the
corner: settings for somebody who has no account yet looked out of place.
The cart is the name's own meaning ("what's yours is on the wagon"): a Galician
one from the side, after a measured drawing, with a plank wheel in front of a level bed that lies on the axle and goes on
as the pole, and a side of planks that holds the packs in. The smallest icons have one plank, because the gaps between more
blur there. One drawing, `packaging/icons/icon.svg`, makes the icon files and the screen, so they can't
drift apart. The icon stands on green; on the screen the cart is straight on the page, its wood brown on the light one and
cream on the dark one (`--wood` in `theme.css`). The name is set
in Overlock Black (SIL Open Font License) and kept as outlines in `wordmark.svg`, so no font is loaded.
