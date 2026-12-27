<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:01.176251
+ Revised: 	2026/12/27 06:05:56.367432
-->

# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed

- Fixed scrolled pages showing under the clock and the other icons of an Android phone's status bar.
- Fixed the browser test reading the sign-ups before they had loaded on a busy computer.
- Fixed the build of the Google Play bundle, which stopped at the end because no release has a file of its name.

## [0.5.0] - 2026-12-27

### Added

- Added a flag before the sign-in and in the settings that opens the list of languages, each with its flag and its own name.
- Added a bundle for Google Play, which updates its apps itself: without the updater or the permission it needs.

### Changed

- Made the app look for a new version every time it opens, and every hour while it stays open. It said so up to a day late.
- Made the app look for new versions before the sign-in even when that is turned off, because the settings aren't there.

### Removed

- Removed the settings from the screens before the sign-in. Only the language can be changed there.
- Removed "System" from the languages. The app still follows the system until one is chosen.

### Fixed

- Fixed a warning when building for Android.

## [0.4.0] - 2026-12-26

### Changed

- Reduced the screens before the sign-in to one centred column: the cart, the name, a shorter line and the form.
- Moved the settings before the sign-in behind a gear in the corner. They take the screen while they are open.

### Removed

- Removed the three steps and the green panel from the first screen.

### Fixed

- Fixed the settings, and with them the updates, being out of reach while the server couldn't be reached.
- Fixed the Edit button showing on preorders that had arrived, when nothing in them can change any more.
- Fixed the keyboard losing its place when the settings before the sign-in opened or closed.
- Fixed the Windows typing test, which looked for the settings where they were before.

## [0.3.0] - 2026-12-25

### Added

- Added two ways to share out units, for shops to choose from: give people what they asked for until units run out, or give
  each person up to a limit first. Selkar works out who gets how many.
- Added changing the way, the limit and the total, up or down, until the units arrive. The shares are worked out again.
- Added a notification with the new number for whoever's number of units changes.

### Changed

- Sorted the people who signed up by name, and removed the time they signed up.
- Reworded what a buyer reads while the units aren't shared out.
- Redrew the cart of the icon and the first screen like a real Galician one: its bed lies on the axle, behind the wheel, and
  goes on straight as the pole, and a side of planks holds the packs in.
- Made the app need server 0.2.0. Older installed ones can't open an account on it until they are updated.
- Updated the checkout action of the checks on GitHub to one that runs on a supported Node.

### Removed

- Removed writing how many units each person gets.
- Removed every mention of account types outside the admins' screen.

### Fixed

- Fixed white status bar icons on the blank window while the Android app starts.

## [0.2.0] - 2026-12-25

### Added

- Added Selkar's name in its own lettering, and three steps on the first screen that say how a preorder goes.

### Changed

- Redrew the icon: the cart has the plank wheel of a Galician one and stands on green.
- Redesigned the screens before the sign-in around the cart, beside the form on a computer and over it on a phone. Its wheel
  turns while the server is waited for.

## [0.1.0] - 2026-12-25

### Added

- Added settings for each device: the language (the system's, Galician or English) and a light or dark look.
- Added an updater for Windows and Android, which checks GitHub and GitLab once a day and installs only files signed by Selkar.
  On Android it opens the permission it needs first, and then offers the update again. A copy for everyone on the computer
  asks for an administrator while it is still open, says so where the computer allows none, and all that the
  administrator's run writes stays in its folder.
- Added an About section with the version, the author, the licences and where to report a problem.
- Added the app's icon, and its name for screen readers.
- Added a Windows installer, for everyone on the computer or for one person, and a portable program, Android packages, and a web release that opens without a connection.
- Added Android's way back: it leads to the screen before, and the app draws under the system's bars.
- Added the notification list with its bell, computer notifications, and a choice of which kinds show outside the app. Android has
  pushes ready too, but this version is built without them: there it shows notifications only inside the app.
- Added the buyer screens: finding preorders, signing up, declining, and following every sign-up.
- Added the vendor screens: writing preorders, moving them on, sharing out the units, and marking them collected.
- Added remembering the screen, the search and the filters between runs.
- Added a user guide.
- Added signing up, in and out, on this device or everywhere. The sign-in is kept where each system protects it.
- Added opening a shop, which an admin approves, and editing it in place.
- Added an admin screen to approve shops and give accounts priority.
- Added the project skeleton and the health check: a home screen in Galician and English, light and dark, that says whether the
  server can be reached.
