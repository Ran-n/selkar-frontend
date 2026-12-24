#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 18:46:22.190250
Revised: 2026/12/25 00:14:26.213691

Update the real Android app to a newer version on an emulator, as a person would, from a release served here.

It builds the app twice in debug (as it is, and as 9.9.9), told whom to ask and which key to trust as it is built, since
an Android app gets no environment. The app finds 9.9.9 by itself, Android wants a permission first and then asks the
person, and the new version says so once it is opened.

Usage: uv run --no-project --with blake3 --with websockets python tests/android/update.py emulator-5580 [--built]
Needs ANDROID_HOME, NDK_HOME and JAVA_HOME. It takes only an emulator, and removes the app from it at the end.
"""

import json
import os
import re
import shutil
import subprocess
import sys
import time
import urllib.request
from pathlib import Path

from websockets.sync.client import connect

ROOT = Path(__file__).resolve().parents[2]
sys.path += [str(ROOT / "packaging"), str(ROOT / "tests")]
from forge import NEWER, Forge, new_key
from release_files import version
from unlocking import unlock

APP = ROOT / "crates" / "app" / "selkar"
APK = ROOT / "target/dx/selkar/debug/android/app/app/build/outputs/apk/debug/app-debug.apk"
SCRATCH = ROOT / "target" / "update-test-android"
PACKAGE = "com.breren.selkar"
PORT = 8097


def build(of: str, key: str) -> None:
    """The app in debug as version `of`."""
    env = os.environ | {
        "SELKAR_RELEASE_TARGET": "android-x86_64",
        "SELKAR_UPDATE_SOURCES": f"http://127.0.0.1:{PORT}/github|http://127.0.0.1:{PORT}/gitlab",
        "SELKAR_UPDATE_KEY": key,
    }
    if of != version():
        env["SELKAR_TEST_VERSION"] = of
    command = ["dx", "build", "--platform", "android", "--target", "x86_64-linux-android"]
    subprocess.run(command, cwd=APP, check=True, env=env)
    shutil.copyfile(APK, SCRATCH / f"{of}.apk")


class Phone:
    """An emulator, by its name."""

    def __init__(self, name: str) -> None:
        """Take only an emulator: a real phone may be plugged in too."""
        if not name.startswith("emulator-"):
            raise SystemExit(f"{name} is no emulator")
        self.name = name

    def adb(self, *arguments: str) -> str:
        """What adb answers for this phone."""
        command = ["adb", "-s", self.name, *arguments]
        done = subprocess.run(command, capture_output=True, text=True, encoding="utf-8", check=False)
        return done.stdout + done.stderr

    def shown(self) -> list[tuple[str, int, int]]:
        """Every text on the screen, with the middle of its place."""
        self.adb("shell", "uiautomator", "dump", "/data/local/tmp/screen.xml")
        screen = self.adb("shell", "cat", "/data/local/tmp/screen.xml")
        found = re.findall(r'text="([^"]+)"[^>]*?bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', screen)
        return [(text, (int(a) + int(c)) // 2, (int(b) + int(d)) // 2) for text, a, b, c, d in found]

    def wait_for(self, wanted: str, seconds: int = 60) -> tuple[int, int]:
        """The place of the last text that fits `wanted`, once there is one."""
        deadline, seen = time.monotonic() + seconds, []
        while time.monotonic() < deadline:
            seen = self.shown()
            if places := [(x, y) for text, x, y in seen if re.fullmatch(wanted, text)]:
                return places[-1]
            time.sleep(1)
        self.picture("failed")
        raise SystemExit(f"{wanted!r} never came up; the screen says {[text for text, _, _ in seen]}")

    def tap(self, wanted: str) -> None:
        """Tap a text, once it is there."""
        x, y = self.wait_for(wanted)
        self.adb("shell", "input", "tap", str(x), str(y))

    def picture(self, name: str) -> None:
        """Keep what the screen shows."""
        with (SCRATCH / f"{name}.png").open("wb") as out:
            subprocess.run(["adb", "-s", self.name, "exec-out", "screencap", "-p"], stdout=out, check=True)

    def open(self) -> None:
        """Open the app from the launcher."""
        self.adb("shell", "monkey", "-p", PACKAGE, "-c", "android.intent.category.LAUNCHER", "1")

    def ask(self, script: str) -> object:
        """What a script says in the app's page, through its web view's debug port; None while there is no page."""
        process = self.adb("shell", "pidof", PACKAGE).strip()
        self.adb("forward", f"tcp:{PORT + 1}", f"localabstract:webview_devtools_remote_{process}")
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{PORT + 1}/json", timeout=5) as told:
                address = json.load(told)[0]["webSocketDebuggerUrl"]
            with connect(address, open_timeout=5) as page:
                asked = {"expression": script, "returnByValue": True, "userGesture": True}
                page.send(json.dumps({"id": 1, "method": "Runtime.evaluate", "params": asked}))
                return json.loads(page.recv(timeout=10))["result"]["result"].get("value")
        except OSError, IndexError, TimeoutError:
            return None

    def reads(self, news: str, seconds: int = 60) -> None:
        """Wait for the app's message to say `news`."""
        deadline, said = time.monotonic() + seconds, None
        while time.monotonic() < deadline:
            said = self.ask("document.querySelector('.news p')?.textContent")
            if said == news:
                return
            time.sleep(1)
        self.picture("failed")
        raise SystemExit(f"the app never said {news!r}, but {said!r}")

    def press(self, button: str) -> None:
        """Press a button of the app's message."""
        found = f"[...document.querySelectorAll('.news button')].find(b => b.textContent === {json.dumps(button)})"
        if not self.ask(f"(() => {{ const b = {found}; b?.click(); return !!b; }})()"):
            raise SystemExit(f"the app's message has no {button!r}")


def walk(phone: Phone) -> None:
    """Update the app that is open."""
    phone.reads(f"Selkar {NEWER} is available.", 150)
    phone.picture("offered")
    phone.press("Update")
    # Android's own screen for the permission opens; it is given from here, and Back returns to the app
    phone.wait_for("Install unknown apps", 180)
    phone.picture("permission")
    phone.adb("shell", "appops", "set", PACKAGE, "REQUEST_INSTALL_PACKAGES", "allow")
    phone.adb("shell", "input", "keyevent", "BACK")
    phone.reads("Allow Selkar to install apps, then press Update again.")
    phone.picture("allow")
    phone.press("Update")
    phone.wait_for(".*update this app.*|.*Update this app.*|.*update to this.*")
    phone.picture("confirm")
    phone.tap("Update|UPDATE")
    deadline = time.monotonic() + 60
    while phone.adb("shell", "pidof", PACKAGE).strip() and time.monotonic() < deadline:
        time.sleep(1)
    time.sleep(5)
    phone.open()
    phone.reads(f"Updated to Selkar {NEWER}.")
    phone.picture("updated")


def newer_release() -> Forge:
    """A forge that holds the newer version; both are built first, unless `--built` says they are."""
    SCRATCH.mkdir(parents=True, exist_ok=True)
    secret, public = SCRATCH / "release.key", SCRATCH / "release.pub"
    if "--built" not in sys.argv:
        public.write_text(new_key(secret), encoding="utf-8")
        for of in (NEWER, version()):
            build(of, public.read_text(encoding="utf-8"))
    folder = SCRATCH / "forge"
    folder.mkdir(exist_ok=True)
    newer = folder / f"selkar-{NEWER}-android-x86_64.apk"
    shutil.copyfile(SCRATCH / f"{NEWER}.apk", newer)
    forge = Forge([newer], PORT)
    forge.sign(secret)
    return forge


def main() -> None:
    """Build, install the version as it is, and update it."""
    phone, forge = Phone(sys.argv[1]), newer_release()
    unlock(lambda command: phone.adb("shell", command))
    phone.adb("uninstall", PACKAGE)
    if "Success" not in (told := phone.adb("install", str(SCRATCH / f"{version()}.apk"))):
        raise SystemExit(told)
    phone.adb("reverse", f"tcp:{PORT}", f"tcp:{PORT}")
    try:
        phone.open()
        walk(phone)
    finally:
        phone.adb("uninstall", PACKAGE)
        phone.adb("reverse", "--remove", f"tcp:{PORT}")
        phone.adb("forward", "--remove", f"tcp:{PORT + 1}")
        forge.server.shutdown()
    print("the Android app updates itself")


if __name__ == "__main__":
    main()
