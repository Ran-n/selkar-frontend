#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/24 12:22:22.794160
Revised: 2026/12/25 18:22:14.321823

The real Android app on an emulator, light and dark: no server, signing in, and staying signed in when it is closed.

Usage: uv run --no-project --with playwright python tests/android/walk.py emulator-5554 [--shots DIR]
Build the app first with SELKAR_API_URL=http://127.0.0.1:8768 and any SELKAR_GOOGLE_SERVICES (docs/development.md). It takes only an emulator, puts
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
import urllib.parse
from collections.abc import Iterator
from http.cookies import SimpleCookie
from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[2]
sys.path.append(str(ROOT / "tests" / "web"))
import trade  # noqa: E402 in tests/web, found through the path above
import walker  # noqa: E402
from people import Person  # noqa: E402
from stand_in import COOKIE, StandIn  # noqa: E402
from unlocking import unlock  # noqa: E402

APK = ROOT / "target/dx/selkar/debug/android/app/app/build/outputs/apk/debug/app-debug.apk"
PACKAGE = "com.breren.selkar"
ACTIVITY = f"{PACKAGE}/dev.dioxus.main.MainActivity"
PORT = 8768
DEVTOOLS = 9333
ADB_TIMEOUT = 120  # seconds; installing is the slowest
NOTIFY = "android.permission.POST_NOTIFICATIONS"
EMAIL = "someone@example.org"
ADMIN = "admin@example.org"
PASSPHRASE = "correct-horse-battery"
SIGNED_OUT = "I don't have an account yet"
_log = logging.getLogger("tests.android.walk")


class Api(http.server.BaseHTTPRequestHandler):
    """The stand-in for selkar-backend, over HTTP and with tokens."""

    stand_in = StandIn()

    def do_GET(self) -> None:
        body = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))) or "{}")
        cookies = SimpleCookie(self.headers.get("Cookie", ""))  # the people of tests/web/people.py have one
        session = cookies[COOKIE].value if COOKIE in cookies else self.headers.get("Authorization", "")
        path, _, query = self.path.removeprefix("/api/v1").partition("?")
        wanted = dict(urllib.parse.parse_qsl(query))
        route = f"{self.command} {path}"
        status, answer, new = Api.stand_in.answer(route, wanted, body, session.removeprefix("Bearer "))
        text = b"" if answer is None else json.dumps(answer).encode()
        self.send_response(status)
        if new:
            self.send_header("Set-Cookie", f"{COOKIE}={new}; Path=/")
        if text:
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(text)))
        self.end_headers()
        self.wfile.write(text)

    do_POST = do_PUT = do_PATCH = do_DELETE = do_GET

    def log_message(self, format: str, *args: object) -> None:
        _log.debug(format, *args)


class Phone:
    """An emulator, by its name."""

    def __init__(self, name: str) -> None:
        if not name.startswith("emulator-"):
            raise SystemExit(f"{name} is no emulator")
        self.name = name

    def adb(self, *arguments: str) -> bytes:
        done = subprocess.run(
            ["adb", "-s", self.name, *arguments], capture_output=True, check=False, timeout=ADB_TIMEOUT
        )
        if done.returncode:
            _log.warning("adb %s: %s", " ".join(arguments), done.stderr.decode(errors="replace").strip())
        return done.stdout

    def shell(self, command: str) -> str:
        return self.adb("shell", command).decode(errors="replace")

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
        self.phone.shell(f"am start -n {ACTIVITY}")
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

    def bars(self, *, signed_in: bool) -> None:
        """The bars' icons are dark where the page is light; before the sign-in its top is green in both looks."""
        below = self.scheme == "light"
        wanted = {"STATUS": below and signed_in, "NAVIGATION": below}

        def are_right() -> bool:
            windows = self.phone.shell("dumpsys window windows").split("Window #")
            ours = next((window for window in windows if f"{ACTIVITY}}}" in window), "")
            return bool(ours) and all((f"LIGHT_{bar}_BARS" in ours) == dark for bar, dark in wanted.items())

        wait(are_right, f"{self.scheme}: the bars' icons can be read, signed in: {signed_in}", 15)

    def sign_in(self) -> None:
        """Writes in both fields: a tap on a name moves to its field."""
        for name, text in (("Email", EMAIL), ("Password", PASSPHRASE)):
            self.tap(name)
            time.sleep(1)  # the keyboard comes up and moves the page
            self.phone.shell(f"input text '{text}'")
        self.phone.shell("input keyevent KEYCODE_ENTER")
        self.see("Preorders")


def check(walk: Walk) -> None:
    """No server; signing in; closed and opened again; without a server again; signed out for good."""
    phone = walk.phone
    phone.shell(f"cmd uimode night {'yes' if walk.scheme == 'dark' else 'no'}; am force-stop {PACKAGE}")
    time.sleep(3)  # Android takes the old task away later, and with it an app started meanwhile
    phone.shell(f"pm clear {PACKAGE}")
    time.sleep(3)
    walk.open(SIGNED_OUT)
    with served():
        walk.look("welcome")
        walk.bars(signed_in=False)
        walk.sign_in()
        walk.look("account")
        walk.bars(signed_in=True)
        walk.open("Preorders")
        kept = phone.shell(f"run-as {PACKAGE} cat shared_prefs/vault.xml")
        assert 'name="token"' in kept and "session-" not in kept, "the token isn't kept encrypted"
    walk.open("Can't reach the server")
    walk.look("unreachable")
    with served():
        walk.tap("Retry")
        walk.see("Preorders")
        alive = phone.shell(f"pidof {PACKAGE}")
        phone.shell("input keyevent KEYCODE_BACK")
        phone.shell(f"am start -W -n {ACTIVITY}")
        walk.see("Preorders")
        assert alive and alive == phone.shell(f"pidof {PACKAGE}"), "Back ended the app"
        walk.tap("Account")
        walk.tap("Sign out")
        walk.see(SIGNED_OUT)
        walk.bars(signed_in=False)
        walk.open(SIGNED_OUT)


@contextlib.contextmanager
def allowed(phone: Phone) -> Iterator[None]:
    """Android asks whether the app may notify once somebody signs up, and not before; this says yes."""
    asked = threading.Event()
    done = threading.Event()

    def answer() -> None:
        while not done.is_set():
            if place := phone.place_of("Allow"):
                phone.shell(f"input tap {place[0]} {place[1]}")
                asked.set()
                return

    assert NOTIFY not in phone.shell(f"dumpsys package {PACKAGE} | grep granted=true"), "allowed before asking"
    answering = threading.Thread(target=answer, daemon=True)
    answering.start()
    try:
        yield
    finally:
        done.set()
        answering.join()
    assert asked.is_set(), "Android never asked"


class Pushes:
    """Pushes as Google's service hands them over, which only root may, for one account of the stand-in."""

    def __init__(self, walk: Walk, email: str) -> None:
        self.walk, self.phone, self.notices = walk, walk.phone, Api.stand_in.notices
        self.account = Api.stand_in.accounts[email]["id"]

    def about(self, title: str) -> dict:
        """The account's newest entry about that preorder."""
        mine = (entry for entry in reversed(self.notices.entries) if entry["account"] == self.account)
        return next(entry for entry in mine if self.notices.whole(entry["preorder"])["title"] == title)

    def send(self, title: str, account: int) -> None:
        entry = self.about(title)
        data = {"notification": entry["id"], "account": account, "kind": "arrived", "preorder": entry["preorder"]}
        data |= {"title": f"'{title}'", "google.message_id": f"m{time.monotonic_ns()}"}
        extras = " ".join(f"--es {name} {value}" for name, value in data.items())
        receiver = f"{PACKAGE}/com.google.firebase.iid.FirebaseInstanceIdReceiver"
        self.phone.shell(f"am broadcast -a com.google.android.c2dm.intent.RECEIVE -n {receiver} {extras}")

    def is_shown(self, title: str) -> bool:
        return f"{title} has arrived at the shop" in self.phone.shell("dumpsys notification --noredact")

    def arrive(self, title: str) -> None:
        self.send(title, self.account)
        wait(lambda: self.is_shown(title), f"a notification about {title}")

    def open(self, title: str) -> None:
        """Presses it: the app shows that preorder, and the entry is read."""
        self.phone.shell("cmd statusbar expand-notifications")
        self.walk.tap(f"{title} has arrived at the shop")
        self.walk.see(title)
        self.walk.see("What has happened")
        wait(lambda: self.about(title)["read_at"], "the entry is read")


def push(walk: Walk, number: int) -> None:
    """With the app closed, in the background, for somebody else, and after signing out."""
    phone, pushes = walk.phone, Pushes(walk, f"d{number}@example.org")
    first, second = trade.TITLE.format(number), trade.WAITING.format(f"b{number}@example.org")
    phone.shell("input keyevent KEYCODE_HOME")
    wait(lambda: not phone.shell(f"am kill {PACKAGE}; pidof {PACKAGE} || true").strip(), "the app is closed")
    # the made-up project never gives a token
    kept = f"/data/data/{PACKAGE}/shared_prefs/pushes.xml"
    phone.shell(f"sed -i 's#</map>#<string name=\"token\">phone-{number}</string></map>#' {kept}")
    pushes.arrive(first)
    phone.shell("cmd statusbar expand-notifications")
    walk.see(f"{first} has arrived at the shop")
    walk.look("push")
    pushes.open(first)
    walk.look("push-opened")
    wait(lambda: pushes.notices.phones.get(pushes.account) == f"phone-{number}", "the server has the phone")
    phone.shell("input keyevent KEYCODE_HOME")
    preorder = next(each["id"] for each in Api.stand_in.trade.preorders.values() if each["title"] == second)
    pushes.notices.tell(pushes.account, "arrived", preorder)
    pushes.arrive(second)
    pushes.open(second)
    phone.shell("input keyevent KEYCODE_BACK")
    wait(lambda: phone.place_of("What has happened") is None, "Back leaves the preorder")
    walk.see(second)
    walk.look("back-in-the-list")
    pushes.arrive(first)
    pushes.send(second, account=0)
    walk.tap("Account")
    walk.tap("Sign out")
    walk.see(SIGNED_OUT)
    wait(lambda: not pushes.is_shown(first), "its notifications are gone")
    pushes.send(first, pushes.account)
    time.sleep(3)  # nothing says that a push was dropped
    assert not pushes.is_shown(first), "shown with nobody signed in"
    assert not pushes.is_shown(second), "shown to somebody else"


def follow_a_preorder(phone: Phone, theme: tuple[int, str], shots: Path | None) -> None:
    """The browser's walk through a whole preorder, in the app's own web view, signed out."""
    number, scheme = theme
    url, vendor = f"http://127.0.0.1:{PORT}", f"vendor{number}@example.org"
    admin = Person(url, ADMIN, walker.PASSWORD).sign_in()
    person = Person.new(url, vendor, ("Uxía", walker.PASSWORD))
    shop = person.ask("POST /vendors", {"name": f"A Tenda {number}", "description": ""})["id"]
    admin.ask(f"POST /admin/vendors/{shop}/status", {"status": "approved", "note": ""})
    process = phone.shell(f"pidof {PACKAGE}").strip()
    phone.adb("forward", f"tcp:{DEVTOOLS}", f"localabstract:webview_devtools_remote_{process}")
    try:
        with sync_playwright() as playwright:
            browser = playwright.chromium.connect_over_cdp(f"http://127.0.0.1:{DEVTOOLS}", no_defaults=True)
            walk = walker.Walk(browser.contexts[0].pages[0], ("en-GB", scheme, "android"), shots)
            walk.sign_in(vendor)
            walk.press("shop_tab")
            with allowed(phone):
                trade.trade(walk, url, (number, vendor))
    finally:
        phone.adb("forward", "--remove", f"tcp:{DEVTOOLS}")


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
    Api.stand_in.sign_up({"email": ADMIN, "display_name": "Admin", "password": walker.PASSWORD})
    phone.adb("root")  # to hand over a push
    phone.adb("wait-for-device")
    unlock(phone.shell)
    night = phone.shell("cmd uimode night").rpartition(":")[2].strip()
    try:
        phone.adb("install", "-r", str(APK))
        phone.adb("reverse", f"tcp:{PORT}", f"tcp:{PORT}")
        for theme in enumerate(("dark", "light"), 1):
            check(Walk(phone, theme[1], args.shots))
            with served():
                follow_a_preorder(phone, theme, args.shots)
                push(Walk(phone, theme[1], args.shots), theme[0])
    finally:
        phone.shell(f"cmd uimode night {night}; rm -f /data/local/tmp/selkar.xml")
        phone.adb("reverse", "--remove", f"tcp:{PORT}")
        phone.adb("uninstall", PACKAGE)
    _log.info("the app passed on Android in both themes")


if __name__ == "__main__":
    main()
