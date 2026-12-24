#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/12/24 12:22:19.221899
#+ Revised: 	2026/12/24 12:22:19.221899
# ------------------------------------------------------------------------------

# The checks to run before every push to main: `bash packaging/ci.sh`, or one part of them.
#
#   scripts   the Python files
#   rust      format, Clippy for desktop and web with warnings as errors, every test with the line gate, cargo audit
#   web       the home screen in a real browser
#
# The Android test needs an emulator, so it is run by hand (docs/development.md).
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

scripts() {
    uvx ruff@0.14.9 check packaging tests
    uvx ruff@0.14.9 format --check packaging tests
}

rust() {
    cargo fmt --all -- --check
    cargo clippy --locked --workspace --all-targets -- -D warnings
    cargo clippy --locked -p selkar --features desktop -- -D warnings
    cargo clippy --locked -p selkar --features web --target wasm32-unknown-unknown -- -D warnings
    cargo coverage
    cargo audit
}

web() {
    (cd crates/app/selkar && dx build --platform web)
    # Playwright's own browser: starting the installed Edge from a script crashes Windows 10
    uv run --no-project --with playwright playwright install --only-shell chromium
    uv run --no-project --with playwright python -I tests/web/home.py target/dx/selkar/debug/web/public
}

case "${1:-all}" in
    scripts) scripts ;;
    rust) rust ;;
    web) web ;;
    all) scripts; rust; web ;;
    *) echo "usage: bash packaging/ci.sh [scripts | rust | web]" >&2; exit 2 ;;
esac
