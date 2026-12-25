<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:01.176251
+ Revised: 	2026/12/25 16:07:40.327099
-->

# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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
