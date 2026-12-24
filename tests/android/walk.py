#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/24 12:22:22.794160
Revised: 2026/12/24 12:22:22.794160

The real Android app on an emulator, light and dark: no server, signing in, and staying signed in when it is closed.

Usage: python tests/android/walk.py emulator-5554 [--shots DIR]
Build the app first with SELKAR_API_URL=http://127.0.0.1:8768 (docs/development.md). It takes only an emulator, puts
its night mode back and removes the app from it at the end.
"""

import argparse
import contextlib
import http.server
import json
import logging
import re
import subprocess
import sys
import threading
import time
from collections.abc import Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.append(str(ROOT / "tests" / "web"))
from stand_in import StandIn  # noqa: E402 in tests/web, found through the path above

APK = ROOT / "target/dx/selkar/debug/android/app/app/build/outputs/apk/debug/app-debug.apk"
PACKAGE = "com.breren.selkar"
ACTIVITY = f"{PACKAGE}/dev.dioxus.main.MainActivity"
PORT = 8768
PIN = "1111"
UNLOCK_TRIES = 4  # under the five wrong ones that make the phone wait
EMAIL = "someone@example.org"
PASSPHRASE = "correct-horse-battery"
SIGNED_OUT = "I don't have an account yet"
_log = logging.getLogger("tests.android.walk")


class Api(http.server.BaseHTTPRequestHandler):
    """The stand-in for selkar-backend, over HTTP and with tokens."""

    stand_in = StandIn()

    def do_GET(self) -> None:
        body = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))) or "{}")
        session = self.headers.get("Authorization", "").removeprefix("Bearer ")
        route = f"{self.command} {self.path.removeprefix('/api/v1')}"
        status, answer, _ = Api.stand_in.answer(route, {}, body, session)
        text = b"" if answer is None else json.dumps(answer).encode()
        self.send_response(status)
        if text:
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(text)))
        self.end_headers()
        self.wfile.write(text)

    do_POST = do_DELETE = do_GET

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
        for _ in range(UNLOCK_TRIES):
            self.shell("input keyevent KEYCODE_WAKEUP; wm dismiss-keyguard")
            if "RUNNING_UNLOCKED" in self.shell("dumpsys user"):
                return
            time.sleep(3)  # right after a boot the lock screen takes a while to listen
            self.shell(f"input text {PIN}; input keyevent KEYCODE_ENTER")
            time.sleep(5)
        raise SystemExit(f"{self.name} stays locked")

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


@contextlib.contextmanager
def served() -> Iterator[None]:
    """The stand-in, while it runs."""
    server = http.server.ThreadingHTTPServer(("127.0.0.1", PORT), Api)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    try:
        yield
    finally:
        server.shutdown()
        server.server_close()


class Walk:
    """The app in one theme."""

    def __init__(self, phone: Phone, scheme: str, shots: Path | None) -> None:
        self.phone, self.scheme, self.shots = phone, scheme, shots

    def open(self, wanted: str) -> None:
        """Starts the app from nothing and waits for a text."""
        self.phone.shell(f"am force-stop {PACKAGE}")
        self.phone.shell(f"am start -W -n {ACTIVITY}")
        self.see(wanted)

    def see(self, wanted: str) -> tuple[int, int]:
        return wait(lambda: self.phone.place_of(wanted), f"{self.scheme}: {wanted}")

    def tap(self, text: str) -> None:
        x, y = self.see(text)
        self.phone.shell(f"input tap {x} {y}")

    def look(self, name: str) -> None:
        if self.shots:
            picture = self.phone.adb("exec-out", "screencap", "-p")
            (self.shots / f"android-{name}-{self.scheme}.png").write_bytes(picture)

    def sign_in(self) -> None:
        """Writes in both fields: a tap on a name moves to its field."""
        for name, text in (("Email", EMAIL), ("Password", PASSPHRASE)):
            self.tap(name)
            time.sleep(1)  # the keyboard comes up and moves the page
            self.phone.shell(f"input text '{text}'")
        self.phone.shell("input keyevent KEYCODE_ENTER")
        self.see("Open a shop")


def check(walk: Walk) -> None:
    """No server; signing in; closed and opened again; without a server again; signed out for good."""
    phone = walk.phone
    phone.shell(f"cmd uimode night {'yes' if walk.scheme == 'dark' else 'no'}; pm clear {PACKAGE}")
    walk.open(SIGNED_OUT)
    with served():
        walk.look("welcome")
        walk.sign_in()
        walk.look("account")
        walk.open("Open a shop")
        kept = phone.shell(f"run-as {PACKAGE} cat shared_prefs/vault.xml")
        assert 'name="token"' in kept and "session-" not in kept, "the token isn't kept encrypted"
    walk.open("Can't reach the server")
    walk.look("unreachable")
    with served():
        walk.tap("Retry")
        walk.see("Open a shop")
        alive = phone.shell(f"pidof {PACKAGE}")
        phone.shell("input keyevent KEYCODE_BACK")
        phone.shell(f"am start -W -n {ACTIVITY}")
        walk.see("Open a shop")
        assert alive and alive == phone.shell(f"pidof {PACKAGE}"), "Back ended the app"
        walk.tap("Sign out")
        walk.see(SIGNED_OUT)
        walk.open(SIGNED_OUT)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("emulator")
    parser.add_argument("--shots", type=Path)
    args = parser.parse_args()
    logging.basicConfig(level=logging.INFO)
    if args.shots:
        args.shots.mkdir(parents=True, exist_ok=True)
    phone = Phone(args.emulator)
    Api.stand_in.sign_up({"email": EMAIL, "display_name": "Uxia", "password": PASSPHRASE})
    phone.unlock()
    night = phone.shell("cmd uimode night").rpartition(":")[2].strip()
    try:
        phone.adb("install", "-r", str(APK))
        phone.adb("reverse", f"tcp:{PORT}", f"tcp:{PORT}")
        for scheme in ("light", "dark"):
            check(Walk(phone, scheme, args.shots))
    finally:
        phone.shell(f"cmd uimode night {night}; rm -f /data/local/tmp/selkar.xml")
        phone.adb("reverse", "--remove", f"tcp:{PORT}")
        phone.adb("uninstall", PACKAGE)
    _log.info("the app passed on Android in both themes")


if __name__ == "__main__":
    main()
