#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 17:46:20.306671
Revised: 2026/12/24 23:39:48.201800

Update the real Windows app to a newer version, as a person would, from a release served on this computer.

It builds the app twice in debug (as it is, and as 9.9.9), since only a debug build takes a test key and another place
to ask. Then, for a portable copy, one installed for this user and one for all users: the app starts, finds 9.9.9 by
itself within a minute and a bit, is told to update, closes, and the new version starts and says so. First, the same
file signed by a stranger is refused and the program stays as it was. The copy for all users takes an account that may
be an administrator, and Windows asks, if this computer is set to. No window is shown, and what is touched outside
target/update-test (the installations and, for the copy Windows itself opens again, the app's own data) is taken away
again; it refuses to run where Selkar is installed or has data.

Usage: uv run --no-project --with blake3 --with playwright python tests/desktop/update.py [--built]
(--built: use the last run's two builds)
"""

import os
import shutil
import socket
import subprocess
import sys
import time
from pathlib import Path

from playwright.sync_api import Page, expect, sync_playwright

ROOT = Path(__file__).resolve().parents[2]
sys.path += [str(ROOT / "packaging"), str(ROOT / "packaging" / "windows"), str(ROOT / "tests")]
from appended_assets import append
from build import find_iscc, pack
from forge import NEWER, Forge, new_key
from release_files import version
from test_installer import (
    ALL_USERS,
    ONE_USER,
    PROGRAM_FILES,
    Mode,
    clean_up,
    record,
    refuse_beside_real_one,
    run_setup,
    uninstall,
    wait_until,
)

APP = ROOT / "crates" / "app" / "selkar"
BUILT = ROOT / "target" / "dx" / "selkar" / "debug" / "windows" / "app"
SCRATCH = ROOT / "target" / "update-test"
SETTINGS = Path(os.environ["APPDATA"]) / "Breren" / "selkar"
OURS = SCRATCH / "release.key"
# the first check comes a minute to a minute and a half after the start, and a busy computer adds to it
OFFERED = 240_000


def free_port() -> int:
    """A port nothing listens on."""
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


def build(of: str, key: str) -> None:
    """The app in debug as version `of`, one file with its assets inside. What the administrator's run and the copy
    Windows opens again must know is built in: they don't get this test's environment."""
    env = os.environ | {
        "SELKAR_HIDDEN_WINDOW": "1",
        "SELKAR_RELEASE_TARGET": "windows-x86_64",
        "SELKAR_UPDATE_KEY": key,
    }
    env |= {} if of == version() else {"SELKAR_TEST_VERSION": of}
    shutil.rmtree(BUILT, ignore_errors=True)
    subprocess.run(["dx", "build", "--platform", "desktop"], cwd=APP, check=True, env=env)
    program = SCRATCH / f"{of}.exe"
    shutil.copyfile(BUILT / "selkar.exe", program)
    append(program, BUILT / "assets")


def newer_release() -> Forge:
    """The newer version's portable program and installer, on a forge."""
    folder = SCRATCH / "forge"
    folder.mkdir()
    portable, setup = (folder / f"selkar-{NEWER}-windows-x86_64-{form}.exe" for form in ("portable", "setup"))
    shutil.copyfile(SCRATCH / f"{NEWER}.exe", portable)
    pack(find_iscc(), portable, (NEWER, setup))
    return Forge([portable, setup])


class Copy:
    """One copy of the app, with its own data, seen through its web view's debug port."""

    def __init__(self, folder: Path, forge: Forge, key: str) -> None:
        """Say where it is, whom it asks and which key it trusts."""
        self.program, self.port = folder / "selkar.exe", free_port()
        self.data = SCRATCH / f"data-{folder.name}"
        self.env = os.environ | {
            "SELKAR_HIDDEN_WINDOW": "1",
            "SELKAR_DATA_DIR": str(self.data),
            "SELKAR_UPDATE_DIR": str(self.data / "downloads"),
            "SELKAR_RELEASE_TARGET": "windows-x86_64",
            "SELKAR_UPDATE_SOURCES": forge.sources,
            "SELKAR_UPDATE_KEY": key,
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS": f"--remote-debugging-port={self.port}",
        }

    def start(self) -> None:
        """Start it."""
        subprocess.Popen([str(self.program)], env=self.env)

    def says(self) -> str:
        """The version of the program on the disk."""
        command = [str(self.program), "--version"]
        return subprocess.run(command, capture_output=True, text=True, check=True, timeout=30).stdout.strip()

    def running(self) -> bool:
        """Whether a copy runs from this folder."""
        script = f"(Get-Process selkar -EA SilentlyContinue | ? Path -eq '{self.program}' | Measure-Object).Count"
        command = ["powershell", "-NoProfile", "-Command", script]
        return subprocess.run(command, capture_output=True, text=True, check=True).stdout.strip() != "0"

    def stop(self) -> None:
        """End it, and wait until it has."""
        script = f"Get-Process selkar -EA SilentlyContinue | ? Path -eq '{self.program}' | Stop-Process -Force"
        subprocess.run(["powershell", "-NoProfile", "-Command", script], check=False)
        wait_until(lambda: not self.running())


def window_of(playwright: object, copy: Copy) -> Page:
    """The app's page, once its web view answers."""
    deadline = time.monotonic() + 60
    while True:
        try:
            browser = playwright.chromium.connect_over_cdp(f"http://127.0.0.1:{copy.port}")
            return browser.contexts[0].pages[0]
        except Exception:
            if time.monotonic() > deadline:
                raise
            time.sleep(0.5)


def check_update(playwright: object, copy: Copy, picture: str) -> None:
    """The copy finds the newer version by itself, updates when told, and starts again as it."""
    copy.start()
    page = window_of(playwright, copy)
    news = page.locator(".news")
    expect(news).to_contain_text(f"Selkar {NEWER}", timeout=OFFERED)
    page.screenshot(path=str(SCRATCH / f"{picture}-offered.png"))
    news.get_by_role("button").first.click()
    wait_until(lambda: copy.says() == f"Selkar {NEWER}")
    time.sleep(3)  # the old copy's web view lets go of the port
    page = window_of(playwright, copy)
    expect(page.locator(".news")).to_contain_text(NEWER, timeout=30_000)
    page.screenshot(path=str(SCRATCH / f"{picture}-updated.png"))
    copy.stop()


def check_update_for_all(playwright: object, copy: Copy) -> None:
    """The copy in Program Files updates through the administrator's run, and Windows opens the newer one again."""
    copy.start()
    news = window_of(playwright, copy).locator(".news")
    expect(news).to_contain_text(f"Selkar {NEWER}", timeout=OFFERED)
    news.get_by_role("button").first.click()
    wait_until(lambda: (record(ALL_USERS) or {}).get("DisplayVersion") == NEWER and copy.running())
    if copy.says() != f"Selkar {NEWER}" or not copy.running():
        raise SystemExit(f"the copy for all users is {copy.says()}, running: {copy.running()}")
    wait_until(lambda: not (copy.program.parent / "selkar-setup.pid").exists())
    if (copy.program.parent / "selkar-setup.pid").exists():
        raise SystemExit("the installer didn't finish")
    copy.stop()


def check_refusal(playwright: object, copy: Copy) -> None:
    """A stranger's signature is refused, and the program stays as it was."""
    before = copy.program.read_bytes()
    copy.start()
    page = window_of(playwright, copy)
    news = page.locator(".news")
    expect(news).to_contain_text(NEWER, timeout=OFFERED)
    news.get_by_role("button").first.click()
    expect(news.locator(".actions button")).to_have_count(2, timeout=60_000)
    page.screenshot(path=str(SCRATCH / "refused.png"))
    copy.stop()
    if copy.program.read_bytes() != before:
        raise SystemExit("a file signed by a stranger replaced the program")


def place_portable(name: str) -> Path:
    """A folder with the program as it is now, as a person keeps a portable one."""
    folder = SCRATCH / name
    folder.mkdir()
    shutil.copyfile(SCRATCH / f"{version()}.exe", folder / "selkar.exe")
    return folder


def install(folder: Path, mode: Mode) -> Path:
    """The program as it is now, put in place by its installer."""
    setup = SCRATCH / "setup.exe"
    pack(find_iscc(), SCRATCH / f"{version()}.exe", (version(), setup))
    run_setup(setup, f"/DIR={folder}", *mode.flags)
    return folder


def prepare() -> str:
    """Empty the scratch folder's own folders and build both versions, unless `--built` says they are; the test key."""
    SCRATCH.mkdir(parents=True, exist_ok=True)
    for left in SCRATCH.iterdir():
        if left.is_dir():
            shutil.rmtree(left)
    kept = SCRATCH / "release.pub"  # the builds carry it
    if "--built" not in sys.argv[1:]:
        kept.write_text(new_key(OURS), encoding="utf-8")
        for of in (NEWER, version()):
            build(of, kept.read_text(encoding="utf-8"))
    return kept.read_text(encoding="utf-8")


def check_listed() -> None:
    """The installed apps list says the newer version."""
    if (said := (record() or {}).get("DisplayVersion")) != NEWER:
        raise SystemExit(f"the installed apps list says {said}")


def main() -> None:
    """Build, then update each kind of copy."""
    refuse_beside_real_one()
    if SETTINGS.exists():
        raise SystemExit(f"Selkar has data here; not testing beside it: {SETTINGS}")
    key, stranger = prepare(), SCRATCH / "stranger.key"
    forge, copies = newer_release(), []
    new_key(stranger)
    try:
        with sync_playwright() as playwright:
            forge.sign(stranger)
            copies.append(Copy(place_portable("refused"), forge, key))
            check_refusal(playwright, copies[-1])
            forge.sign(OURS)
            copies.append(Copy(place_portable("portable"), forge, key))
            check_update(playwright, copies[-1], "portable")
            copies.append(Copy(install(SCRATCH / "installed", ONE_USER), forge, key))
            check_update(playwright, copies[-1], "installed")
            check_listed()
            uninstall(copies[-1].program.parent)
            copies.append(Copy(install(PROGRAM_FILES, ALL_USERS), forge, key))
            check_update_for_all(playwright, copies[-1])
            uninstall(PROGRAM_FILES, ALL_USERS)
    finally:
        for copy in copies:
            copy.stop()
        forge.server.shutdown()
        clean_up(SCRATCH / "installed")
        clean_up(PROGRAM_FILES, ALL_USERS)
        shutil.rmtree(SETTINGS, ignore_errors=True)
    print("every kind of copy updates itself, and a stranger's file is refused")


if __name__ == "__main__":
    main()
