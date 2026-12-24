#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/24 12:22:23.158484
Revised: 2026/12/24 12:22:23.158484

The home screen in a real browser: with a working server and without one, light and dark, Galician and English.

Usage: uv run --no-project --with playwright python -I tests/web/home.py PUBLIC [--server URL] [--shots DIR]
PUBLIC is the folder `dx build --platform web` made. The page and /api share an origin, as in production. Without
--server a stand-in answers the health route, so the test needs nothing else running.
"""

import argparse
import functools
import http.server
import logging
import threading
import urllib.error
import urllib.request
from pathlib import Path

from playwright.sync_api import Browser, Page, expect, sync_playwright

TEXTS = {
    "en-GB": ("Connected", "Can't reach the server", "Retry"),
    "gl-ES": ("Conectado", "Non se pode conectar co servidor", "Tentar de novo"),
}
MIN_CONTRAST = 4.5
SIZES = {"phone": (390, 844), "desktop": (1280, 800)}
# Luminance contrast of an element's text against the nearest painted background behind it.
CONTRAST = """el => {
  const rgb = c => c.match(/[\\d.]+/g).map(Number);
  const light = c => { const [r, g, b] = rgb(c).map(v => { v /= 255;
    return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }); return 0.2126*r + 0.7152*g + 0.0722*b; };
  let back = el;
  while (back.parentElement && getComputedStyle(back).backgroundColor === 'rgba(0, 0, 0, 0)') back = back.parentElement;
  const [a, b] = [light(getComputedStyle(el).color), light(getComputedStyle(back).backgroundColor)].sort((x, y) => y - x);
  return (a + 0.05) / (b + 0.05);
}"""
_log = logging.getLogger("tests.web.home")


class Site(http.server.SimpleHTTPRequestHandler):
    """The built page, with /api passed on to `server`, or answered here when there is none."""

    server_url: str | None = None
    down = False

    def do_GET(self) -> None:
        if not self.path.startswith("/api/"):
            super().do_GET()
            return
        status, body = self.api()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.end_headers()
        self.wfile.write(body)

    def api(self) -> tuple[int, bytes]:
        if Site.down:
            return 502, b"{}"
        if Site.server_url is None:
            return 200, b'{"status": "ok"}'
        try:
            with urllib.request.urlopen(Site.server_url + self.path, timeout=5) as answer:
                return answer.status, answer.read()
        except urllib.error.URLError as error:
            _log.warning("the server didn't answer: %s", error)
            return 502, b"{}"

    def log_message(self, format: str, *args: object) -> None:
        _log.debug(format, *args)


def check_look(page: Page, scheme: str) -> None:
    """The ground matches the scheme and every text can be read on it."""
    ground = page.evaluate("getComputedStyle(document.body).backgroundColor")
    dark = sum(int(part) for part in ground[4:-1].split(",")) < 3 * 128
    assert dark == (scheme == "dark"), f"{scheme}: the ground is {ground}"
    for text in page.locator("h1, p, button").all():
        contrast = text.evaluate(CONTRAST)
        assert contrast >= MIN_CONTRAST, f"{scheme}: {text.inner_text()!r} has contrast {contrast:.2f}"
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth"), "the page scrolls sideways"


def check(browser: Browser, url: str, case: tuple[str, str, str], shots: Path | None) -> None:
    """One language, theme and size: unreachable, then connected after a retry."""
    locale, scheme, size = case
    connected, unreachable, retry = TEXTS[locale]
    width, height = SIZES[size]
    context = browser.new_context(locale=locale, color_scheme=scheme, viewport={"width": width, "height": height})
    page = context.new_page()
    problems: list[str] = []
    page.on("pageerror", lambda error: problems.append(str(error)))
    for state, text in (("unreachable", unreachable), ("connected", connected)):
        Site.down = state == "unreachable"
        if Site.down:
            page.goto(url)
        else:
            page.get_by_role("button", name=retry).click()
        expect(page.locator(".state")).to_have_text(text, timeout=20_000)
        check_look(page, scheme)
        if shots:
            page.screenshot(path=shots / f"{state}-{locale[:2]}-{scheme}-{size}.png")
    assert not problems, problems
    context.close()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("public", type=Path)
    parser.add_argument("--server")
    parser.add_argument("--shots", type=Path)
    args = parser.parse_args()
    logging.basicConfig(level=logging.INFO)
    Site.server_url = args.server
    if args.shots:
        args.shots.mkdir(parents=True, exist_ok=True)
    handler = functools.partial(Site, directory=str(args.public))
    with http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler) as site:
        threading.Thread(target=site.serve_forever, daemon=True).start()
        with sync_playwright() as playwright:
            browser = playwright.chromium.launch()
            for locale in TEXTS:
                for scheme in ("light", "dark"):
                    for size in SIZES:
                        check(browser, f"http://127.0.0.1:{site.server_port}/", (locale, scheme, size), args.shots)
            browser.close()
        site.shutdown()
    _log.info("the home screen passed in every language, theme and size")


if __name__ == "__main__":
    main()
