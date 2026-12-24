"""The app in a real browser, from no server to a priority account, light and dark, in Galician and English.

Usage: uv run --no-project --with playwright python tests/web/walk.py PUBLIC [--server URL] [--shots DIR]
PUBLIC is the folder `dx build --platform web` made. Without --server a stand-in answers (stand_in.py). A real server
needs an account admin@example.org that is an admin, with the password below (docs/development.md).
"""

import argparse
import itertools
import logging
from pathlib import Path

import look
from playwright.sync_api import Browser, Page, expect, sync_playwright
from served import Site, serve

PASSWORD = "correct horse battery"
ADMIN = "admin@example.org"
SIZES = {"phone": (390, 844), "desktop": (1280, 800)}
TEXTS = {
    "en-GB": {
        "unreachable": "Can't reach the server", "retry": "Retry", "email": "Email", "password_field": "Password",
        "name": "Your name, as others see it", "in": "Sign in", "up": "Create account",
        "to_up": "I don't have an account yet", "wrong": "Email or password is wrong.",
        "short": "The password needs at least 12 characters.", "open": "Open a shop", "shop": "Shop name",
        "what": "What you sell", "apply": "Send for approval", "pending": "Waiting for approval", "admin": "Admin",
        "note": "Note for the shop (optional)", "reject": "Reject", "approve": "Approve", "edit": "Edit", "save": "Save",
        "rejected": "Not approved", "approved": "Approved", "find": "Find", "give": "Give priority",
        "is_priority": "Priority account", "priority": "You have priority", "out": "Sign out",
    },
    "gl-ES": {
        "unreachable": "Non se pode conectar co servidor", "retry": "Tentar de novo", "email": "Correo electrónico",
        "password_field": "Contrasinal", "name": "O teu nome, como o ven os demais", "in": "Iniciar sesión",
        "up": "Crear conta", "to_up": "Aínda non teño conta", "wrong": "O correo ou o contrasinal non son correctos.",
        "short": "O contrasinal debe ter polo menos 12 caracteres.", "open": "Abrir unha tenda", "shop": "Nome da tenda",
        "what": "Que vendes", "apply": "Enviar para aprobar", "pending": "Pendente de aprobación",
        "admin": "Administración", "note": "Nota para a tenda (opcional)", "reject": "Rexeitar", "approve": "Aprobar",
        "edit": "Editar", "save": "Gardar", "rejected": "Non aprobada", "approved": "Aprobada", "find": "Buscar",
        "give": "Dar prioridade", "is_priority": "Conta prioritaria", "priority": "Tes prioridade",
        "out": "Pechar sesión",
    },
}  # fmt: skip
_log = logging.getLogger("tests.web.walk")
_numbers = itertools.count(1)


class Walk:
    """One browser with one language, theme and size."""

    def __init__(self, page: Page, case: tuple[str, str, str], shots: Path | None) -> None:
        self.page, self.case, self.shots = page, case, shots
        self.texts = TEXTS[case[0]]

    def press(self, name: str) -> None:
        self.page.get_by_role("button", name=self.texts[name], exact=True).click()

    def write(self, label: str, text: str) -> None:
        self.page.get_by_label(self.texts[label]).fill(text)

    def see(self, name: str) -> None:
        expect(self.page.get_by_text(self.texts[name]).first).to_be_visible(timeout=20_000)

    def look(self, name: str) -> None:
        locale, scheme, size = self.case
        look.check(self.page, scheme, self.shots and self.shots / f"{name}-{locale[:2]}-{scheme}-{size}.png")

    def sign_in(self, email: str) -> None:
        self.write("email", email)
        self.write("password_field", PASSWORD)
        self.press("in")

    def sign_out(self) -> None:
        self.press("out")
        self.see("to_up")


def arrive(walk: Walk, url: str) -> None:
    """No server, then a retry."""
    Site.down = True
    walk.page.goto(url)
    walk.see("unreachable")
    walk.look("1-unreachable")
    Site.down = False
    walk.press("retry")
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
    walk.see("open")
    walk.page.reload()
    walk.see("open")
    assert walk.page.evaluate("document.cookie") == "", "a script can read the session"
    walk.look("4-account")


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


def walk_through(browser: Browser, url: str, case: tuple[str, str, str], shots: Path | None) -> None:
    """The whole way, as one person after another."""
    locale, scheme, size = case
    width, height = SIZES[size]
    context = browser.new_context(locale=locale, color_scheme=scheme, viewport={"width": width, "height": height})
    walk = Walk(context.new_page(), case, shots)
    problems: list[str] = []
    walk.page.on("pageerror", lambda error: problems.append(str(error)))
    number = next(_numbers)
    email, shop = f"buyer{number}@example.org", f"A Tenda {number}"
    arrive(walk, url)
    sign_up(walk, email)
    apply(walk, shop)
    decide(walk, shop, "reject")
    walk.page.reload()
    walk.sign_out()
    walk.sign_in(email)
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
    walk.see("approved")
    walk.see("priority")
    walk.look("10-approved-with-priority")
    assert not problems, problems
    context.close()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("public", type=Path)
    parser.add_argument("--server")
    parser.add_argument("--shots", type=Path)
    args = parser.parse_args()
    logging.basicConfig(level=logging.INFO)
    if args.shots:
        args.shots.mkdir(parents=True, exist_ok=True)
    if not args.server:
        Site.stand_in.sign_up({"email": ADMIN, "display_name": "Admin", "password": PASSWORD})
    with serve(args.public, args.server) as url, sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        for case in itertools.product(TEXTS, ("light", "dark"), SIZES):
            walk_through(browser, url, case, args.shots)
        browser.close()
    _log.info("the app passed in every language, theme and size")


if __name__ == "__main__":
    main()
