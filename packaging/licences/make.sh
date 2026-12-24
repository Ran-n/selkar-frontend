#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/12/24 12:09:01.353953
#+ Revised: 	2026/12/24 17:23:39.594924
# ------------------------------------------------------------------------------

# Writes the licences of every crate inside the app, for About. Run it when a dependency changes; needs
# cargo-about (cargo install cargo-about --locked).
set -euo pipefail
cd "$(dirname "$0")/../.."

here=$PWD
out=$here/crates/ui/settings/assets/third-party-licences.txt
(cd crates/app/selkar && cargo about generate --features desktop,web,mobile -c "$here/packaging/licences/about.toml" \
  "$here/packaging/licences/about.hbs" -o "$out")
sed -i 's/\r$//' "$out"
