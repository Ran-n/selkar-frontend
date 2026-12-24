#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 17:49:06.779003
Revised: 2026/12/24 18:12:33.255182

Open the web release (target/web-site) as a visitor would, in Playwright's own Chromium: it draws its first screen on
the page's own colour and with its styles, day and night, with its icon and no error. Then its host goes away and it
opens again.

Usage: uv run --no-project --with playwright python tests/web/release.py [--shots DIR]
"""

import argparse
import sys
from pathlib import Path

from playwright.sync_api import Browser, Page, expect, sync_playwright

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).parent))
from served import serve

# counts the frames in which a button is there with the browser's own look
UNSTYLED = """window.unstyled = 0; (function look() {
  const button = document.querySelector('button');
  if (button && getComputedStyle(button).borderTopStyle === 'outset') window.unstyled += 1;
  requestAnimationFrame(look); })()"""
ROOT_COLOUR = "getComputedStyle(document.documentElement).backgroundColor"
BACKGROUND = {"dark": "rgb(25, 23, 19)", "light": "rgb(244, 241, 234)"}


def visit(browser: Browser, scheme: str, shots: Path | None) -> list[str]:
    """One visitor, whose system is `scheme`; gives what went wrong."""
    context = browser.new_context(viewport={"width": 412, "height": 915}, color_scheme=scheme, locale="en-GB")
    page, wrong = context.new_page(), []
    page.on("pageerror", lambda error: wrong.append(f"{scheme}: {error}"))
    page.route("**/*.wasm", lambda route: (page.wait_for_timeout(500), route.continue_()))
    page.add_init_script(UNSTYLED)
    with serve(ROOT / "target" / "web-site", None) as url:
        failed = lambda request: wrong.append(f"{scheme}: {request.url} failed")  # noqa: E731
        page.on("requestfailed", failed)
        wrong += see_first(page, scheme, url)
        if shots:
            page.screenshot(path=str(shots / f"release-{scheme}.png"))
        wrong += see_chosen(page, scheme)
        page.wait_for_function("navigator.serviceWorker.ready.then(() => true)")
        page.remove_listener("requestfailed", failed)
    page.reload()
    drawn(page)
    if frames := page.evaluate("window.unstyled"):
        wrong.append(f"{scheme}: {frames} frames without styles")
    context.close()
    return wrong


def see_chosen(page: Page, scheme: str) -> list[str]:
    """The look chosen for the device wins over the system's, before and after the app is drawn."""
    other = next(look for look in BACKGROUND if look != scheme)
    page.evaluate(f"localStorage.setItem('selkar.device', JSON.stringify({{theme: '{other}'}}))")
    page.reload(wait_until="commit")
    page.wait_for_function("document.documentElement && document.readyState !== 'loading'")
    before = page.evaluate(ROOT_COLOUR)
    drawn(page)
    found = {before, page.evaluate(ROOT_COLOUR), page.evaluate("getComputedStyle(document.body).backgroundColor")}
    page.evaluate("localStorage.removeItem('selkar.device')")
    return [] if found == {BACKGROUND[other]} else [f"{scheme}: with {other} chosen the page is {found}"]


def see_first(page: Page, scheme: str, url: str) -> list[str]:
    """Open the site for the first time: it has its own colour and styles from the first frame."""
    wrong = []
    page.goto(url, wait_until="commit")
    page.wait_for_function("document.documentElement && document.readyState !== 'loading'")
    colour = page.evaluate(ROOT_COLOUR)
    if colour != BACKGROUND[scheme]:
        wrong.append(f"{scheme}: the page is {colour} before the app is drawn")
    drawn(page)
    if frames := page.evaluate("window.unstyled"):
        wrong.append(f"{scheme}: {frames} frames without styles on the first visit")
    return wrong


def drawn(page: Page) -> None:
    """The first screen is there."""
    expect(page.locator("main h1").first).to_be_visible(timeout=30_000)


def main() -> None:
    """Visit it by night and by day."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--shots", type=Path)
    shots = parser.parse_args().shots
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        wrong = [line for scheme in BACKGROUND for line in visit(browser, scheme, shots)]
        browser.close()
    if wrong:
        raise SystemExit("\n".join(wrong))
    print("the web release opens, with and without its host")


if __name__ == "__main__":
    main()
