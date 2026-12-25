#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 17:33:59.066507
Revised: 2026/12/25 00:19:33.289072

Try the Windows installer as a person would, silently, for one user and for all of them: into a folder that holds their
own files, over itself, and new with the desktop shortcut. It checks the program, its record among the installed apps,
both shortcuts and `selkar --version`, then uninstalls and fails if anything of the app is left or anything of theirs
is gone. Only the first install for one user says so: the later ones show that Setup keeps the mode. The one for all
users says nothing, since that is the default, and needs an account that may be an administrator.

It refuses to run beside a real installation, and deletes only its own folder under target/ and what it installed.

Usage: python packaging/windows/test_installer.py [setup.exe]   (default: the workspace version's, in dist/)
"""

import os
import shutil
import subprocess
import sys
import time
import tomllib
import winreg
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRATCH = ROOT / "target" / "installer-test"
RECORD = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{B57E1ED4-5D15-42AE-ABCD-AF189A96ADA9}_is1"
SILENT = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]
INSTALLED = {"selkar.exe", "unins000.dat", "unins000.exe"}
# what an update for all users leaves until Windows restarts, and the uninstaller must take
LEFT_BY_UPDATES = (
    "selkar-update-setup-9.9.9.exe",
    "selkar-update-setup.log",
    "selkar-setup.pid",
    "selkar-update.reason",
)


@dataclass(frozen=True)
class Mode:
    """Whom an installation is for: where its record is, and where its shortcuts go."""

    flags: tuple[str, ...]
    hive: int
    folders: tuple[str, str]


ONE_USER = Mode(("/CURRENTUSER",), winreg.HKEY_CURRENT_USER, ("Programs", "DesktopDirectory"))
ALL_USERS = Mode((), winreg.HKEY_LOCAL_MACHINE, ("CommonPrograms", "CommonDesktopDirectory"))
PROGRAM_FILES = Path(os.environ.get("PROGRAMFILES", "")) / "Selkar"


def powershell(script: str) -> str:
    """What a line of PowerShell prints."""
    command = ["powershell", "-NoProfile", "-Command", script]
    return subprocess.run(command, capture_output=True, text=True, check=True).stdout.strip()


def shortcuts(mode: Mode) -> list[Path]:
    """Where the shortcuts go, as Windows resolves the folders (the desktop may be in OneDrive)."""
    folders = (powershell(f"[Environment]::GetFolderPath('{name}')") for name in mode.folders)
    return [Path(folder) / "Selkar.lnk" for folder in folders]


def target_of(link: Path) -> Path:
    """The program a shortcut opens."""
    quoted = str(link).replace("'", "''")
    return Path(powershell(f"(New-Object -ComObject WScript.Shell).CreateShortcut('{quoted}').TargetPath"))


def record(mode: Mode = ONE_USER) -> dict[str, str] | None:
    """What the list of installed apps says of Selkar."""
    try:
        with winreg.OpenKey(mode.hive, RECORD) as key:
            names = ("DisplayName", "DisplayVersion", "InstallLocation")
            return {name: str(winreg.QueryValueEx(key, name)[0]) for name in names}
    except FileNotFoundError:
        return None


def need(holds: bool, otherwise: str) -> None:
    """Fail with a reason."""
    if not holds:
        raise SystemExit(f"installer test: {otherwise}")


def wait_until(done: Callable[[], bool]) -> None:
    """The uninstaller finishes in a copy of itself, after the one started has ended."""
    deadline = time.monotonic() + 30
    while time.monotonic() < deadline and not done():
        time.sleep(0.5)


def run_setup(program: Path, *flags: str) -> None:
    """Run the installer or an uninstaller silently, as Windows starts it: with administrator rights if it asks."""
    arguments = subprocess.list2cmdline([*SILENT, *flags]).replace("'", "''")
    quoted = str(program).replace("'", "''")
    code = powershell(f"(Start-Process '{quoted}' -ArgumentList '{arguments}' -Wait -PassThru).ExitCode")
    need(code == "0", f"{program.name} ended with {code}")


def install(setup: Path, folder: Path, *flags: str) -> None:
    """Install silently into `folder`, with the desktop shortcut."""
    run_setup(setup, f"/DIR={folder}", "/TASKS=desktopicon", *flags)


def uninstall(folder: Path, mode: Mode = ONE_USER) -> None:
    """Uninstall, and check that all of the app is gone."""
    run_setup(folder / "unins000.exe")
    wait_until(lambda: record(mode) is None and not any((folder / name).exists() for name in INSTALLED))
    ours = [*(folder / name for name in INSTALLED), *folder.glob("selkar*"), *shortcuts(mode)]
    left = sorted({str(path) for path in ours if path.exists()})
    need(not left, f"the uninstaller left {left}")
    need(record(mode) is None, "the uninstaller left the record among the installed apps")


def check_installed(folder: Path, version: str, mode: Mode) -> None:
    """The program, its record, its shortcuts and what it says of itself."""
    found = {path.relative_to(folder).as_posix() for path in folder.rglob("*")}
    need(found == INSTALLED, f"the folder holds {sorted(found)}")
    other = ALL_USERS if mode is ONE_USER else ONE_USER
    need(record(other) is None, "a second record, for the other kind of installation")
    need(record(mode) is not None, "no record among the installed apps")
    values = record(mode) or {}
    need((values["DisplayName"], values["DisplayVersion"]) == ("Selkar", version), f"the record says {values}")
    program = folder / "selkar.exe"
    for link in shortcuts(mode):
        need(link.is_file() and target_of(link).resolve() == program.resolve(), f"{link} doesn't open the program")
    said = subprocess.run([str(program), "--version"], capture_output=True, text=True, timeout=30, check=True).stdout
    need(said.strip() == f"Selkar {version}", f"--version said {said!r}")


def check_their_files_stay(setup: Path) -> None:
    """In a folder of the person's own, installing, installing again and uninstalling touch only the app."""
    folder = SCRATCH / "Their folder"
    theirs = [folder / "mine.txt", folder / "sub" / "also mine.txt"]
    for path in theirs:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("kept", encoding="utf-8")
    first, again = (lambda: install(setup, folder, *ONE_USER.flags)), (lambda: install(setup, folder))
    for step in (first, again, lambda: uninstall(folder)):
        step()
        need(all(path.is_file() for path in theirs), "files of theirs were deleted")


def check_deletes_only_at_home(setup: Path, folder: Path) -> None:
    """An administrator's setup is told to delete a note outside the program's folder, and doesn't."""
    note = SCRATCH / "somebody's file.txt"
    note.parent.mkdir(parents=True, exist_ok=True)
    note.write_text("kept", encoding="utf-8")
    run_setup(setup, f"/DIR={folder}", f"/PENDING={note}", "/REOPEN=no", *ALL_USERS.flags)
    need(note.is_file(), "an administrator's setup deleted a file outside the program's folder")


def check_for(mode: Mode, setup: Path, folder: Path, version: str) -> None:
    """A new installation, one over itself that isn't told the mode, and its end."""
    for flags in (mode.flags, ()):
        where = (f"/DIR={folder}",) if mode is ONE_USER else ()  # all users: the installer's own default folder
        run_setup(setup, "/TASKS=desktopicon", *where, *flags)
        check_installed(folder, version, mode)
    if mode is ONE_USER:  # the other folder is an administrator's
        for name in LEFT_BY_UPDATES:
            (folder / name).write_text("left", encoding="utf-8")
    else:
        check_deletes_only_at_home(setup, folder)
    uninstall(folder, mode)


def clean_up(folder: Path, mode: Mode = ONE_USER) -> None:
    """Whatever a failed run left installed in `folder` or under it, and the folder."""
    values = record(mode)
    if values and Path(values["InstallLocation"]).resolve().is_relative_to(folder.resolve()):
        uninstaller = Path(values["InstallLocation"]) / "unins000.exe"
        if uninstaller.is_file():
            run_setup(uninstaller)
            wait_until(lambda: record(mode) is None)
    shutil.rmtree(folder, ignore_errors=True)


def refuse_beside_real_one() -> None:
    """Stop where Selkar is really installed, before anything is touched."""
    modes = (ONE_USER, ALL_USERS)
    real = [
        str(path) for path in [PROGRAM_FILES, *(link for mode in modes for link in shortcuts(mode))] if path.exists()
    ]
    need(
        not any(record(mode) for mode in modes) and not real, f"Selkar is installed here; not testing beside it {real}"
    )


def main() -> None:
    """Try the installer."""
    version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
    named = ROOT / "dist" / f"selkar-{version}-windows-x86_64-setup.exe"
    setup = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else named
    need(setup.is_file(), f"{setup} is missing: build it first (packaging/windows/build.py)")
    refuse_beside_real_one()
    try:
        check_their_files_stay(setup)
        check_for(ONE_USER, setup, SCRATCH / "Selkar", version)
        check_for(ALL_USERS, setup, PROGRAM_FILES, version)
    finally:
        clean_up(SCRATCH)
        clean_up(PROGRAM_FILES, ALL_USERS)
    print("the installer works, for one user and for all")


if __name__ == "__main__":
    main()
