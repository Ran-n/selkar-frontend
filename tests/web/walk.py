#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/24 15:15:35.998022
Revised: 2026/12/27 01:24:16.430634

The app in a real browser, from no server to units collected, light and dark, in Galician and English.

Usage: uv run --no-project --with playwright python tests/web/walk.py PUBLIC [--server URL] [--shots DIR]
PUBLIC is the folder `dx build --platform web` made. Without --server a stand-in answers (stand_in.py). A real server
needs an account admin@example.org that is an admin, with the password below (docs/development.md).
"""

import argparse
import concurrent.futures
import itertools
import logging
import re
from pathlib import Path

import trade
from playwright.sync_api import Browser, expect, sync_playwright
from served import Site, serve
from walker import PASSWORD, TEXTS, Walk

ADMIN = "admin@example.org"
AT_ONCE = 4
SCALE = 1
SHOP = "A Tenda {}"
SIZES = {"phone": (390, 844), "desktop": (1280, 800)}
_log = logging.getLogger("tests.web.walk")


def add_admin() -> None:
    """The admin, in this process's stand-in for the server."""
    Site.stand_in.sign_up({"email": ADMIN, "display_name": "Admin", "password": PASSWORD})


def arrive(walk: Walk, url: str) -> None:
    """No server, then a retry."""
    Site.down = True
    walk.page.goto(url)
    walk.see("unreachable")
    expect(walk.page.get_by_role("img", name="Selkar")).to_be_visible()
    walk.look("1-unreachable")
    Site.down = False
    walk.press("retry")
    walk.see("to_up")
    walk.look("1b-sign-in")


def other_locale(locale: str) -> str:
    """The one the walk isn't in."""
    return "en-GB" if locale == "gl-ES" else "gl-ES"


def look_around(walk: Walk) -> None:
    """Before there is an account only the language can be changed, and what was written stays."""
    page, (locale, scheme, size) = walk.page, walk.case
    walk.write("email", "half@example.org")
    expect(page.get_by_text(walk.texts["settings"], exact=True)).to_have_count(0)
    walk.languages().click()
    walk.look("1c-languages")
    page.keyboard.press("Escape")
    expect(page.locator(".languages li")).to_have_count(0)
    walk.languages().click()
    page.mouse.click(10, 10)
    expect(page.locator(".languages li")).to_have_count(0)
    walk.speak(other_locale(locale))
    Walk(page, (other_locale(locale), scheme, size), walk.shots).see("to_up")
    expect(page.get_by_role("textbox").first).to_have_value("half@example.org")
    walk.speak(locale)
    walk.see("to_up")


def sign_up(walk: Walk, email: str) -> None:
    """A wrong password, one that is too short, and then an account that stays signed in."""
    walk.write("email", email)
    walk.write("password_field", "wrong")
    walk.press("in")
    walk.see("wrong")
    walk.look("2-wrong-password")
    walk.press("to_up")
    walk.write("name", "Uxía")
    walk.press("up")
    walk.see("short")
    walk.look("3-short-password")
    walk.write("password_field", PASSWORD)
    walk.press("up")
    walk.press("shop_tab")
    walk.see("open")
    walk.page.reload()
    walk.see("open")
    assert walk.page.evaluate("document.cookie") == "", "a script can read the session"
    walk.look("4-account")


def settings(walk: Walk) -> None:
    """The other look and the other language hold after a new start, and can be changed back."""
    page, (locale, scheme, _) = walk.page, walk.case
    other_look = "light" if scheme == "dark" else "dark"
    other = other_locale(locale)
    walk.press("account_tab")
    walk.look("4b-settings")
    walk.press(other_look)
    walk.speak(other)
    page.reload()
    changed = Walk(page, (other, other_look, walk.case[2]), walk.shots)
    changed.see("look")
    changed.look("4c-settings-changed")
    with page.expect_download() as download:
        changed.press("third_party")
    assert "MIT License" in Path(download.value.path()).read_text(encoding="utf-8")
    walk.languages().click()
    changed.look("4d-languages")
    page.keyboard.press("Escape")
    walk.speak(locale)
    page.get_by_role("group").get_by_role("button").first.click()  # the look of the system
    walk.see("look")
    walk.press("shop_tab")


def apply(walk: Walk, shop: str) -> None:
    """A shop sent for approval."""
    walk.press("open")
    walk.write("shop", shop)
    walk.write("what", "Cartas e xogos de mesa.\nSempre novos.")
    walk.look("5-application")
    walk.press("apply")
    walk.see("pending")
    walk.look("6-pending")
    walk.sign_out()


def decide(walk: Walk, shop: str, verdict: str) -> None:
    """An admin decides about the shop."""
    walk.sign_in(ADMIN)
    walk.press("admin")
    row = walk.page.get_by_role("article").filter(has_text=shop)
    row.get_by_label(walk.texts["note"]).fill("Conta máis do que vendes.")
    walk.look(f"7-{verdict}")
    row.get_by_role("button", name=walk.texts[verdict], exact=True).click()
    expect(row).to_have_count(0)


def give_priority(walk: Walk, email: str) -> None:
    """An admin makes the account a priority one."""
    walk.write("email", email)
    walk.press("find")
    walk.press("give")
    walk.see("is_priority")
    walk.look("9-priority-given")


def walk_through(browser: Browser, url: str, case: tuple[str, str, str, int], shots: Path | None) -> None:
    """The whole way, as one person after another."""
    locale, scheme, size, number = case
    width, height = SIZES[size]
    context = browser.new_context(
        locale=locale, color_scheme=scheme, viewport={"width": width, "height": height}, device_scale_factor=SCALE
    )
    context.set_default_navigation_timeout(120_000)  # a debug build is large, and a busy computer slow
    walk = Walk(context.new_page(), (locale, scheme, size), shots)
    problems: list[str] = []
    walk.page.on("pageerror", lambda error: problems.append(str(error)))
    email, shop = f"buyer{number}@example.org", SHOP.format(number)
    arrive(walk, url)
    look_around(walk)
    sign_up(walk, email)
    settings(walk)
    apply(walk, shop)
    decide(walk, shop, "reject")
    walk.page.reload()
    walk.sign_out()
    walk.sign_in(email)
    walk.press("shop_tab")
    walk.see("rejected")
    walk.look("8-rejected")
    walk.press("edit")
    walk.press("save")
    walk.see("pending")
    walk.sign_out()
    decide(walk, shop, "approve")
    give_priority(walk, email)
    walk.page.reload()
    walk.sign_out()
    walk.sign_in(email)
    walk.press("account_tab")
    walk.see("out")
    expect(walk.page.get_by_text(re.compile("priorit|priorid", re.IGNORECASE))).to_have_count(0)
    walk.look("10-account")
    walk.press("shop_tab")
    walk.see("approved")
    trade.trade(walk, url, (number, email))
    assert not problems, problems
    context.close()


def alone(args: argparse.Namespace, case: tuple[str, str, str, int]) -> None:
    """One case with its own browser and site, so that several can run at once."""
    if not args.server:
        add_admin()
    with serve(args.public, args.server) as url, sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        walk_through(browser, url, case, args.shots)
        browser.close()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("public", type=Path)
    parser.add_argument("--server")
    parser.add_argument("--shots", type=Path)
    args = parser.parse_args()
    logging.basicConfig(level=logging.INFO)
    if args.shots:
        args.shots.mkdir(parents=True, exist_ok=True)
    cases = [(*case, number) for number, case in enumerate(itertools.product(TEXTS, ("light", "dark"), SIZES), 1)]
    with concurrent.futures.ProcessPoolExecutor(AT_ONCE) as pool:
        walks = [pool.submit(alone, args, case) for case in cases]
        for case, walk in zip(cases, walks, strict=True):
            walk.result()
            _log.info("passed: %s", case)


if __name__ == "__main__":
    main()
