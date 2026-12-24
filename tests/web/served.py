#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/24 15:15:35.641522
Revised: 2026/12/24 17:23:28.072809

The built page and /api on one origin, as in production: /api goes to a real server or to the stand-in.
"""

import contextlib
import functools
import http.server
import json
import logging
import threading
import urllib.error
import urllib.parse
import urllib.request
from collections.abc import Iterator
from http.cookies import SimpleCookie
from pathlib import Path

from stand_in import COOKIE, StandIn

_log = logging.getLogger("tests.web.served")


class Site(http.server.SimpleHTTPRequestHandler):
    """The page, and /api behind it."""

    server_url: str | None = None
    stand_in = StandIn()
    down = False

    def do_GET(self) -> None:
        if self.path.startswith("/api/"):
            self.api()
        elif self.path == "/favicon.ico" and not Path(self.translate_path(self.path)).is_file():
            # the browser asks by itself, and may be gone before the answer
            self.close_connection = True
        else:
            super().do_GET()

    def do_POST(self) -> None:
        self.api()

    do_PATCH = do_PUT = do_DELETE = do_POST

    def api(self) -> None:
        body = self.rfile.read(int(self.headers.get("Content-Length", 0)))
        if Site.down:
            self.reply(502, b"{}", None)
        elif Site.server_url:
            self.pass_on(Site.server_url, body)
        else:
            self.stand_in_answers(body)

    def pass_on(self, server: str, body: bytes) -> None:
        kept = {name: self.headers[name] for name in ("Content-Type", "Cookie") if name in self.headers}
        request = urllib.request.Request(server + self.path, body or None, kept, method=self.command)
        try:
            with urllib.request.urlopen(request, timeout=5) as answer:
                self.reply(answer.status, answer.read(), answer.headers["Set-Cookie"])
        except urllib.error.HTTPError as refused:
            self.reply(refused.code, refused.read(), refused.headers["Set-Cookie"])

    def stand_in_answers(self, body: bytes) -> None:
        path, _, query = self.path.removeprefix("/api/v1").partition("?")
        cookies = SimpleCookie(self.headers.get("Cookie", ""))
        session = cookies[COOKIE].value if COOKIE in cookies else ""
        wanted = dict(urllib.parse.parse_qsl(query))
        status, answer, new = Site.stand_in.answer(f"{self.command} {path}", wanted, json.loads(body or "{}"), session)
        cookie = None
        if new is not None:
            cookie = f"{COOKIE}={new}; Path=/; HttpOnly; Secure; SameSite=Strict" + ("" if new else "; Max-Age=0")
        self.reply(status, b"" if answer is None else json.dumps(answer).encode(), cookie)

    def reply(self, status: int, body: bytes, cookie: str | None) -> None:
        self.send_response(status)
        if cookie:
            self.send_header("Set-Cookie", cookie)
        if status != 204:
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
        with contextlib.suppress(ConnectionError):  # the app drops a question it no longer needs the answer to
            self.end_headers()
            self.wfile.write(body)

    def log_message(self, format: str, *args: object) -> None:
        _log.debug(format, *args)


@contextlib.contextmanager
def serve(public: Path, server_url: str | None) -> Iterator[str]:
    """The site's address, while it runs."""
    Site.server_url = server_url
    handler = functools.partial(Site, directory=str(public))
    with http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler) as site:
        threading.Thread(target=site.serve_forever, daemon=True).start()
        try:
            # by name: browsers take a Secure cookie without https from localhost
            yield f"http://localhost:{site.server_port}/"
        finally:
            site.shutdown()
