#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/24 12:22:22.794160
Revised: 2026/12/24 12:22:22.794160

The home screen in the real Android app, on an emulator: without a server and with one, light and dark.

Usage: python tests/android/home.py emulator-5554 [--shots DIR]
Build the app first with SELKAR_API_URL=http://127.0.0.1:8768 (docs/development.md). It takes only an emulator, puts
its night mode back and removes the app from it at the end.
"""

import argparse
import http.server
import logging
import re
import subprocess
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
APK = ROOT / "target/dx/selkar/debug/android/app/app/build/outputs/apk/debug/app-debug.apk"
PACKAGE = "com.breren.selkar"
ACTIVITY = f"{PACKAGE}/dev.dioxus.main.MainActivity"
PORT = 8768
PIN = "1111"
_log = logging.getLogger("tests.android.home")


class Health(http.server.BaseHTTPRequestHandler):
    """A stand-in for the server's health route."""

    def do_GET(self) -> None:
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.end_headers()
        self.wfile.write(b'{"status": "ok"}')

    def log_message(self, format: str, *args: object) -> None:
        _log.debug(format, *args)


class Phone:
    """An emulator, by its name."""

    def __init__(self, name: str) -> None:
        if not name.startswith("emulator-"):
            raise SystemExit(f"{name} is no emulator")
        self.name = name

    def adb(self, *arguments: str) -> bytes:
        done = subprocess.run(["adb", "-s", self.name, *arguments], capture_output=True, check=False)
        if done.returncode:
            _log.warning("adb %s: %s", " ".join(arguments), done.stderr.decode(errors="replace").strip())
        return done.stdout

    def shell(self, command: str) -> str:
        return self.adb("shell", command).decode(errors="replace")

    def unlock(self) -> None:
        """After a boot no app starts until the PIN is entered."""
        self.shell("input keyevent KEYCODE_WAKEUP; wm dismiss-keyguard")
        if "RUNNING_UNLOCKED" not in self.shell("dumpsys user"):
            self.shell(f"input text {PIN}; input keyevent KEYCODE_ENTER")
        wait(lambda: "RUNNING_UNLOCKED" in self.shell("dumpsys user"), "the phone unlocks")

    def place_of(self, text: str) -> tuple[int, int] | None:
        """The middle of `text` on the screen, once it is there."""
        self.shell("uiautomator dump /data/local/tmp/selkar.xml")
        screen = self.shell("cat /data/local/tmp/selkar.xml").replace("&apos;", "'")
        bounds = r'"[^>]*?bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"'
        found = re.search(f'text="{re.escape(text)}{bounds}', screen)
        if not found:
            return None
        left, top, right, bottom = map(int, found.groups())
        return (left + right) // 2, (top + bottom) // 2


def wait(check, what: str, seconds: int = 60):
    """What `check` answers once it is true."""
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        if answer := check():
            return answer
        time.sleep(0.5)
    raise AssertionError(f"not within {seconds} s: {what}")


def check(phone: Phone, scheme: str, shots: Path | None) -> None:
    """Unreachable without a server, then connected after a retry; Back keeps the app alive."""

    def look(state: str) -> None:
        if shots:
            (shots / f"android-{state}-{scheme}.png").write_bytes(phone.adb("exec-out", "screencap", "-p"))

    phone.shell(f"cmd uimode night {'yes' if scheme == 'dark' else 'no'}; am force-stop {PACKAGE}")
    phone.shell(f"am start -W -n {ACTIVITY}")
    wait(lambda: phone.place_of("Can't reach the server"), f"{scheme}: unreachable")
    look("unreachable")
    server = http.server.ThreadingHTTPServer(("127.0.0.1", PORT), Health)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    try:
        x, y = wait(lambda: phone.place_of("Retry"), f"{scheme}: the retry button")
        phone.shell(f"input tap {x} {y}")
        wait(lambda: phone.place_of("Connected"), f"{scheme}: connected")
        look("connected")
    finally:
        server.shutdown()
        server.server_close()
    alive = phone.shell(f"pidof {PACKAGE}")
    phone.shell("input keyevent KEYCODE_BACK")
    phone.shell(f"am start -W -n {ACTIVITY}")
    wait(lambda: phone.place_of("Connected"), f"{scheme}: the app comes back")
    assert alive and alive == phone.shell(f"pidof {PACKAGE}"), "Back ended the app"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("emulator")
    parser.add_argument("--shots", type=Path)
    args = parser.parse_args()
    logging.basicConfig(level=logging.INFO)
    if args.shots:
        args.shots.mkdir(parents=True, exist_ok=True)
    phone = Phone(args.emulator)
    phone.unlock()
    night = phone.shell("cmd uimode night").rpartition(":")[2].strip()
    try:
        phone.adb("install", "-r", str(APK))
        phone.adb("reverse", f"tcp:{PORT}", f"tcp:{PORT}")
        for scheme in ("light", "dark"):
            check(phone, scheme, args.shots)
    finally:
        phone.shell(f"cmd uimode night {night}; rm -f /data/local/tmp/selkar.xml")
        phone.adb("reverse", "--remove", f"tcp:{PORT}")
        phone.adb("uninstall", PACKAGE)
    _log.info("the home screen passed on Android in both themes")


if __name__ == "__main__":
    main()
