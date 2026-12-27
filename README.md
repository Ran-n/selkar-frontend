<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:02.470763
+ Revised: 	2026/12/27 01:24:15.631912
-->

<div align="center">

<img src="packaging/icons/icon.png" alt="Selkar's icon: a Galician cart loaded with two boxes" width="144">

# Selkar

### What's yours is on its way

Shops publish what they are going to bring in, you sign up for it, and you follow it until it arrives.

<a href="https://github.com/Ran-n/selkar-frontend/releases/latest"><img src="assets/badges/download.svg" alt="Download Selkar" height="40"></a>

[![GitHub releases](assets/badges/github-releases.svg)](https://github.com/Ran-n/selkar-frontend/releases)
[![GitLab releases](assets/badges/gitlab-releases.svg)](https://gitlab.com/Ran-n/selkar-frontend/-/releases)

[![Latest version](https://img.shields.io/github/v/release/Ran-n/selkar-frontend?label=version&style=flat-square)](https://github.com/Ran-n/selkar-frontend/releases/latest)
[![Runs on Android, Windows and the web](assets/badges/platforms.svg)](#download-and-install)
[![Galician and English](assets/badges/languages.svg)](#settings-and-languages)
[![License: PBL v2.1](assets/badges/license.svg)](LICENSE)

<img src="assets/screenshots/browse.svg" alt="The preorders open for sign-up on a phone, with a search above them" width="31%">
<img src="assets/screenshots/signed-up.svg" alt="A preorder on a phone: its price, its closing time, and the four units asked for" width="31%">
<img src="assets/screenshots/sign-ups.svg" alt="The list of sign-ups on a phone, with what was granted of each" width="31%">

[Why Selkar?](#why-selkar) · [A preorder](#a-preorder-from-start-to-finish) · [Download](#download-and-install) · [Privacy](#privacy-and-your-data) · [Questions](#questions) · [Run from source](#run-from-source)

</div>

---

## Why Selkar?

Shops take preorders in chats, forms and notebooks. Buyers don't know if they are on the list, and shops lose count.
Selkar keeps one list that both can see.

- **You know where you stand.** Each sign-up says whether you are waiting, how many units you got, and whether they are
  at the shop.
- **You are told.** A notification is waiting when units are shared out, ordered or ready; a computer shows it outside the app too.
- **Shops see what fits.** They give people what they asked for until units run out, or limit how many each
  one gets at first, and Selkar works out who gets units.
- **Changing your mind is fine.** Decline your units until the shop orders them, and somebody else can have them.
- **Shops are checked.** An administrator approves each one before it can publish.

Selkar doesn't handle money: you pay the shop the way you always have.

<div align="center">

<img src="assets/screenshots/shared-out.svg" alt="A shop's screen on a phone: a closed preorder and the two ways to share out its units" width="31%">
<img src="assets/screenshots/notices.svg" alt="The list of notifications on a phone" width="31%">

</div>

---

## A preorder, from start to finish

1. A shop publishes a preorder: 40 boxes, five at most each, open until Friday.
2. You sign up for four. Until Friday you can change that or cancel.
3. Sign-ups close. More people signed up than there are boxes, so the shop shares them out and you get two.
4. The shop orders them, and then they arrive. You are told each time.
5. You collect your two boxes, and the shop marks them as collected.

---

## Download and install

Every version is on [GitHub](https://github.com/Ran-n/selkar-frontend/releases/latest) and [GitLab](https://gitlab.com/Ran-n/selkar-frontend/-/releases).

| On | Get |
| --- | --- |
| **Android** 9 or later | **`selkar-X.Y.Z-android-universal.apk`**. Open it, and allow your browser to install apps if Android asks. |
| **Windows** 10 or 11 | **`selkar-X.Y.Z-windows-x86_64-setup.exe`, the installer.** It installs for everyone on the computer, so Windows asks for administrator permission; choose to install it only for you, and it needs none. `…-portable.exe` is the same app in one file, with nothing to install. |
| **Any browser** | [selkar.breren.com](https://selkar.breren.com). Add it to the home screen to open it like an app. |

The Android and Windows apps tell you when there is a new version, and install it when you say so.

> [!NOTE]
> The app isn't code-signed for Windows, which may say it doesn't know the publisher: choose **More info**, then
> **Run anyway**.

<details>
<summary><b>Check that a download is genuine</b></summary>

Every file has a BLAKE3 checksum (`.b3`) and a signature (`.minisig`) beside it. Check them with
[`b3sum`](https://github.com/BLAKE3-team/BLAKE3) and [`minisign`](https://jedisct1.github.io/minisign/):

```sh
b3sum --check selkar-X.Y.Z-windows-x86_64-setup.exe.b3
minisign -Vm selkar-X.Y.Z-windows-x86_64-setup.exe -P RWQOxMuFT/MBldisSvLhRkEUxaDWCLszwk+d9yobHH4sMKzryo1ZcNdg
```

If a release ever says it is signed with the backup key, use this one instead: `RWRvgJp9TeSzWxBq9yOOto4oRTU/RDGoyzeCyWF+89+swyakBdlo1bRw`.

The Android packages also carry a certificate whose SHA-256 is
`7B:05:D5:98:A9:FA:07:9F:C4:3D:2E:58:BC:E2:ED:9C:FC:AD:FE:F5:5D:A5:6D:0C:88:26:75:72:D3:AB:BA:49`.

</details>

---

## Privacy and your data

- **No ads, no analytics, no tracking.**
- **What is kept:** your email, your display name, your sign-ups, and what you were told about them. Your password is kept
  only as a hash. Backups are kept for two weeks.
- **Shops see your display name**, never your email.
- **On Android, notifications show only inside the app for now.** Pushes will go through Google's Firebase, which would
  carry what happened and the preorder's name; nothing goes there yet.
- **The Android and Windows apps look for a new version** on GitHub and GitLab when they open and once an hour while they
  stay open, and send them nothing about you. You can turn that off under **Account**; before you sign in they always look,
  because an old app may need the new version to let you in.
- **To delete your account**, write to [ran.hash@proton.me](mailto:ran.hash@proton.me) from its address.

---

## Settings and languages

Selkar speaks Galician and English, and has a light and a dark look. It follows your device until you choose: the language
from the flag in the corner before you sign in, and both under **Account**.

---

## Questions

<details>
<summary><b>Is it free?</b></summary>

Yes, for buyers and for shops. The code can be read, changed and used for free for anything non-commercial; making money
with it means sharing some of it, as the [license](LICENSE) says.
</details>

<details>
<summary><b>I signed up. Are the units mine?</b></summary>

Not yet. When sign-ups close the shop shares out what there is, and you may get fewer than you asked for, or none. Units
granted to you are never taken away to give them to somebody else.
</details>

<details>
<summary><b>Is there an iPhone, Mac or Linux app?</b></summary>

No, but the [web app](https://selkar.breren.com) opens in a browser. It isn't tested on an iPhone.
</details>

<details>
<summary><b>What does the name mean?</b></summary>

"What's yours is on the wagon". It is an invented word that joins two old Celtic roots; [the name](docs/name.md) says
which part is true and which isn't.
</details>

<details>
<summary><b>How do I report a problem?</b></summary>

[Open an issue on GitHub](https://github.com/Ran-n/selkar-frontend/issues) or [on GitLab](https://gitlab.com/Ran-n/selkar-frontend/-/issues). [CONTRIBUTING.md](CONTRIBUTING.md#reporting-bugs) says
what to include.
</details>

---

## Run from source

You need [Rust](https://rustup.rs), `dx` (`cargo install dioxus-cli --version 0.7.10 --locked`) and a running
[selkar-backend](https://github.com/Ran-n/selkar-backend).

```sh
git clone https://github.com/Ran-n/selkar-frontend.git
cd selkar-frontend/crates/app/selkar
dx serve --platform web
```

`--platform desktop` opens it in a window instead. Android is in the
[development guide](docs/development.md#android).

---

## Contributing

Contributions are welcome: [CONTRIBUTING.md](CONTRIBUTING.md) explains how. Contributors are recorded in
[CONTRIBUTORS](CONTRIBUTORS), which is also the license's revenue-share record.

---

## Technical details

| Document | What's in it |
| --- | --- |
| [User guide](docs/user-guide.md) | For buyers and for shops |
| [Development guide](docs/development.md) | Building for each platform, tests, releases, layout |
| [Design decisions](docs/design-decisions.md) | Why it is built this way |
| [The name](docs/name.md) | What Selkar means, and what is invented about it |
| [Contributing](CONTRIBUTING.md) | How to report a problem or send a change |
| [Changelog](CHANGELOG.md) | What changed |
| [Contributors](CONTRIBUTORS) | Who made it, and the revenue-share record |
| [selkar-backend](https://github.com/Ran-n/selkar-backend) | The server |

**Built with** Rust and [Dioxus](https://dioxuslabs.com).

**Credits:** Dioxus (MIT or Apache-2.0), two parts of which are kept here with small changes, in `vendor/`; badges made
with [shields.io](https://shields.io), with logos from [Simple Icons](https://simpleicons.org) (CC0). The licenses of
everything inside the app are in its About section.

---

## License

[PayBack License (PBL) v2.1](LICENSE): free for personal and any other non-commercial use; whoever makes money with it
shares part of it with the people who made it.

---

<div align="center">

<a href="https://breren.com"><img src="assets/breren-logo.svg" width="56" alt="Breren"></a>

Made by **[Breren](https://breren.com)**

</div>
