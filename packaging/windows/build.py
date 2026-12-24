#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 18:23:10.197781
Revised: 2026/12/24 17:23:40.820381

Build the Windows release: the portable program, one file that installs nothing, and the installer that carries it.

dx leaves the fonts and pictures in an `assets` folder beside the program; they are appended to it
(appended_assets.py), since both forms ship that one file. Each file gets its `.b3`; the signatures come later, from
the holder of the release key (packaging/release_files.py).

Usage: uv run --no-project --with blake3 python packaging/windows/build.py [--built]   (--built: use dx's last build)
Needs dx and Inno Setup 6 (winget install JRSoftware.InnoSetup). Prints the two files.
"""

import logging
import os
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import release_env
from appended_assets import append
from release_files import ROOT, named, version, write_checksum

HERE = Path(__file__).resolve().parent
APP = ROOT / "crates" / "app" / "selkar"
BUILT = ROOT / "target" / "dx" / "selkar" / "release" / "windows" / "app"


def find_iscc() -> Path:
    """Find Inno Setup's compiler: on PATH, else where the per-user or the machine-wide install puts it."""
    if found := shutil.which("ISCC"):
        return Path(found)
    homes = [(os.environ.get("LOCALAPPDATA"), "Programs"), (os.environ.get("PROGRAMFILES(X86)"), "")]
    for home, folder in homes:
        iscc = Path(home or "") / folder / "Inno Setup 6" / "ISCC.exe"
        if home and iscc.is_file():
            return iscc
    raise SystemExit("no Inno Setup compiler (ISCC.exe): winget install JRSoftware.InnoSetup")


def build_program() -> None:
    """Build the program with dx, told which release file its updater must look for."""
    shutil.rmtree(BUILT, ignore_errors=True)  # dx leaves an earlier build's assets there
    env = release_env.release_env() | {"SELKAR_RELEASE_TARGET": "windows-x86_64"}
    subprocess.run(["dx", "build", "--platform", "desktop", "--release"], cwd=APP, check=True, env=env)


def build_portable() -> Path:
    """Copy the program to its release name, without this computer's paths and with its assets inside."""
    portable = named("-portable.exe")
    shutil.copyfile(BUILT / "selkar.exe", portable)
    release_env.scrub(portable)
    append(portable, BUILT / "assets")
    release_env.check(portable)
    return portable


def pack(iscc: Path, program: Path, out: tuple[str, Path]) -> None:
    """Pack the program into the installer of a version, at a path."""
    of, setup = out
    scratch = ROOT / "target" / "installer"
    scratch.mkdir(parents=True, exist_ok=True)
    licence = scratch / "LICENSE.txt"  # Inno Setup reads UTF-8 only with a byte-order mark
    licence.write_text((ROOT / "LICENSE").read_text(encoding="utf-8"), encoding="utf-8-sig")
    defines = {"AppVersion": of, "SourceExe": program, "LicenseFile": licence}
    defines |= {"OutputDir": setup.parent, "OutputName": setup.stem}
    flags = [f"/D{name}={value}" for name, value in defines.items()]
    subprocess.run([str(iscc), "/Q", *flags, str(HERE / "selkar.iss")], check=True)


def build_installer(iscc: Path, program: Path) -> Path:
    """The release's installer."""
    setup = named("-setup.exe")
    pack(iscc, program, (version(), setup))
    release_env.check(setup)
    return setup


def main() -> None:
    """Build both."""
    iscc = find_iscc()  # before the long build, so a missing Inno Setup fails at once
    if "--built" not in sys.argv[1:]:
        build_program()
    portable = build_portable()
    for path in (portable, build_installer(iscc, portable)):
        write_checksum(path)
        print(path)


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(levelname)s %(name)s: %(message)s")
    main()
