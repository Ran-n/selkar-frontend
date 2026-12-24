<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:02.470763
+ Revised: 	2026/12/24 12:22:02.470763
-->

# Selkar

### What's yours is on its way

Selkar is where shops publish preorders and you sign up for them, then follow each one until it arrives. For the web,
Android and desktop computers, in Galician and English.

> [!NOTE]
> At its very start: so far you can make an account and open a shop, which an admin approves. Preorders come next, and
> there is nothing to download yet. The server is in [selkar-backend](https://github.com/Ran-n/selkar-backend).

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

## Technical details

| Document | What's in it |
| --- | --- |
| [Development guide](docs/development.md) | Building for each platform, tests, layout |
| [Design decisions](docs/design-decisions.md) | Why it is built this way |
| [The name](docs/name.md) | What Selkar means, and what is invented about it |
| [Changelog](CHANGELOG.md) | What changed |

Built with Rust and [Dioxus](https://dioxuslabs.com).

## License

[PayBack License (PBL) v2.1](LICENSE): free for personal and non-commercial use; commercial use shares its revenue.
Contributions are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md) and [CONTRIBUTORS](CONTRIBUTORS).
