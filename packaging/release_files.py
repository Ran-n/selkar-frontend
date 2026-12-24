#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 18:23:00.642213
Revised: 2026/12/24 17:23:40.077440

What a release's files share: their names, their BLAKE3 checksums and their signatures.

The names come from `selkar-sign names`, the same function the app's updater uses. The signing key is decrypted from
`~/.release-keys` (docs/development.md, "Releases") straight into `selkar-sign`, never onto the disk.

Usage: python packaging/release_files.py sign FILE...   writes FILE.b3 and FILE.minisig beside each, and checks them
"""

import logging
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DIST = ROOT / "dist"
SIGNING_KEY = Path.home() / ".release-keys" / "selkar-release-signing.key.gpg"
TOOL = ["cargo", "run", "--quiet", "--release", "--package", "selkar-sign", "--"]
_log = logging.getLogger("packaging.release_files")


def version() -> str:
    """The version being released: the workspace's."""
    return tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]


def named(ending: str) -> Path:
    """Where the release file whose name ends in `ending` goes."""
    names = subprocess.run([*TOOL, "names"], cwd=ROOT, check=True, capture_output=True, text=True).stdout.split()
    found = [name for name in names if name.endswith(ending)]
    if len(found) != 1:
        raise SystemExit(f"{ending} names {found}, not one of {names}")
    DIST.mkdir(exist_ok=True)
    return DIST / found[0]


def write_checksum(path: Path) -> Path:
    """Write `<path>.b3` as `b3sum` does."""
    import blake3  # only the scripts that finish a file need it

    checksum = path.with_name(path.name + ".b3")
    checksum.write_text(
        f"{blake3.blake3(path.read_bytes()).hexdigest()}  {path.name}\n", encoding="utf-8", newline="\n"
    )
    return checksum


def sign(paths: list[Path], key: Path = SIGNING_KEY) -> None:
    """Write `<path>.minisig` beside each of `paths`, and check them against the keys built into the app."""
    if not key.is_file():
        raise SystemExit(f"{key} is missing: only its holder can sign a release")
    for path in paths:
        path.with_name(path.name + ".minisig").unlink(missing_ok=True)
    decrypt = ["gpg", "--batch", "--quiet", "--pinentry-mode", "error", "--decrypt", str(key)]
    with subprocess.Popen(decrypt, stdout=subprocess.PIPE) as gpg:
        signed = subprocess.run([*TOOL, "sign", "-", *map(str, paths)], stdin=gpg.stdout, cwd=ROOT, check=False)
    if gpg.returncode or signed.returncode:
        raise SystemExit("nothing was signed")
    subprocess.run([*TOOL, "verify", *map(str, paths)], cwd=ROOT, check=True)


def main() -> None:
    """Sign the files named."""
    if sys.argv[1:2] != ["sign"] or len(sys.argv) < 3:
        raise SystemExit(__doc__)
    paths = [Path(name).resolve() for name in sys.argv[2:]]
    for path in paths:
        write_checksum(path)
    sign(paths)


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(levelname)s %(name)s: %(message)s")
    main()
