#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/24 15:15:40.565782
Revised: 2026/12/27 05:16:20.606506

Someone walking through the app in one language, theme and size.
"""

from pathlib import Path

import look
from playwright.sync_api import Locator, Page, expect

# milliseconds; the checks share the computer with other builds, and the first page is the slowest
PATIENCE = 60_000
expect.set_options(timeout=PATIENCE)
PASSWORD = "correct horse battery"
TEXTS = {
    "en-GB": {
        "unreachable": "Can't reach the server", "retry": "Retry", "email": "Email", "password_field": "Password",
        "name": "Your name, as others see it", "in": "Sign in", "up": "Create account",
        "to_up": "I don't have an account yet", "wrong": "Email or password is wrong.",
        "short": "The password needs at least 12 characters.", "open": "Open a shop", "shop": "Shop name",
        "what": "What you sell", "apply": "Send for approval", "pending": "Waiting for approval", "admin": "Admin",
        "note": "Note for the shop (optional)", "reject": "Reject", "approve": "Approve", "edit": "Edit", "save": "Save",
        "rejected": "Not approved", "approved": "Approved", "find": "Find", "give": "Give priority",
        "is_priority": "Priority account", "out": "Sign out",
        "shop_tab": "Shop", "account_tab": "Account", "sign_ups_tab": "Sign-ups", "preorders_tab": "Preorders",
        "new": "New preorder", "title": "What it is", "price": "Price (optional)", "total": "Units in total",
        "most": "At most per person", "create": "Create draft", "open_it": "Open sign-ups",
        "close_it": "Close sign-ups now", "order_it": "Mark as ordered", "arrive_it": "Mark as arrived",
        "finish_it": "Finish", "yes": "Yes, go on", "is_open": "Open", "search": "Search", "more": "One more",
        "sign_me_up": "Sign me up", "you_asked": "You asked for 4", "share": "Share out the units",
        "as_asked": "Give people what they asked for, until units run out",
        "limited": "Give each person up to a limit first, so that more people get some",
        "limit": "Units for each person at first", "who": "Selkar works out who gets units.",
        "still_time": "You can still sign up", "none": "Nothing is open", "now_two": "{}: you now get 2",
        "one_of_four": "Granted 1 of 4", "asked_two": "You asked for 2",
        "confirm": "Confirm", "refresh": "Refresh", "partly": "Granted 2 of 4", "arrived": "Arrived",
        "collect": "Mark as collected", "collected": "Collected: 2", "all": "Select all", "finished": "Finished",
        "cancel_some": "Cancel with a note", "buyers_note": "Note for the buyers (optional)",
        "you_got": "You got 2 of 2", "decline": "Decline", "declined": "Declined", "back": "Back",
        "bell": "Notifications", "bell_5": "Notifications, 5 unread", "bell_4": "Notifications, 4 unread",
        "has_arrived": "{} has arrived at the shop", "read_all": "Mark all as read",
        "outside": "On your phone and computer", "arrive_switch": "Your units arrive",
        "too_late": "Sign-ups are closed.", "says": "The shop says: Non chega",
        "settings": "Settings", "look": "Look", "light": "Light", "dark": "Dark",
        "third_party": "Third-party licences",
    },
    "gl-ES": {
        "unreachable": "Non se pode conectar co servidor", "retry": "Tentar de novo", "email": "Correo electrónico",
        "password_field": "Contrasinal", "name": "O teu nome, como o ven os demais", "in": "Iniciar sesión",
        "up": "Crear conta", "to_up": "Aínda non teño conta", "wrong": "O correo ou o contrasinal non son correctos.",
        "short": "O contrasinal debe ter polo menos 12 caracteres.", "open": "Abrir unha tenda", "shop": "Nome da tenda",
        "what": "Que vendes", "apply": "Enviar para aprobar", "pending": "Pendente de aprobación",
        "admin": "Administración", "note": "Nota para a tenda (opcional)", "reject": "Rexeitar", "approve": "Aprobar",
        "edit": "Editar", "save": "Gardar", "rejected": "Non aprobada", "approved": "Aprobada", "find": "Buscar",
        "give": "Dar prioridade", "is_priority": "Conta prioritaria",
        "out": "Pechar sesión",
        "shop_tab": "Tenda", "account_tab": "Conta", "sign_ups_tab": "Reservas", "preorders_tab": "Prevendas",
        "new": "Nova prevenda", "title": "Que é", "price": "Prezo (opcional)", "total": "Unidades en total",
        "most": "Máximo por persoa", "create": "Crear borrador", "open_it": "Abrir as reservas",
        "close_it": "Pechar xa as reservas", "order_it": "Marcar como encargada", "arrive_it": "Marcar como chegada",
        "finish_it": "Rematar", "yes": "Si, adiante", "is_open": "Aberta", "search": "Buscar", "more": "Unha máis",
        "sign_me_up": "Reservar", "you_asked": "Pediches 4", "share": "Repartir as unidades",
        "as_asked": "Darlle a cada quen o que pediu, ata que se acaben as unidades",
        "limited": "Darlle primeiro a cada persoa ata un límite, para que cheguen a máis xente",
        "limit": "Unidades por persoa ao principio", "who": "Selkar calcula a quen lle tocan unidades.",
        "still_time": "Aínda podes reservar", "none": "Agora mesmo non hai nada", "now_two": "{}: as túas unidades pasan a ser 2",
        "one_of_four": "Concedidas 1 de 4", "asked_two": "Pediches 2",
        "confirm": "Confirmar", "refresh": "Actualizar", "partly": "Concedidas 2 de 4", "arrived": "Chegou",
        "collect": "Marcar como recollidas", "collected": "Recollidas: 2", "all": "Seleccionar todas",
        "finished": "Rematada", "cancel_some": "Cancelar cunha nota",
        "buyers_note": "Nota para quen reservou (opcional)", "you_got": "Tocáronche 2 de 2", "decline": "Renunciar",
        "bell": "Avisos", "bell_5": "Avisos, 5 sen ler", "bell_4": "Avisos, 4 sen ler",
        "has_arrived": "{}: as túas unidades xa están na tenda", "read_all": "Marcar todo como lido",
        "outside": "No móbil e no ordenador", "arrive_switch": "Chegan as túas unidades",
        "declined": "Renunciada", "back": "Volver", "too_late": "As reservas están pechadas.",
        "says": "A tenda di: Non chega",
        "settings": "Axustes", "look": "Aspecto", "light": "Claro", "dark": "Escuro",
        "third_party": "Licenzas de terceiros",
    },
}  # fmt: skip

NAMES = {"en-GB": "English", "gl-ES": "Galego"}


class Walk:
    """One browser with one language, theme and size."""

    def __init__(self, page: Page, case: tuple[str, str, str], shots: Path | None) -> None:
        self.page, self.case, self.shots = page, case, shots
        self.texts = TEXTS[case[0]]

    def press(self, name: str) -> None:
        self.page.get_by_role("button", name=self.texts[name], exact=True).click()

    def languages(self) -> Locator:
        """The button with the flag, which opens the list."""
        return self.page.locator(".languages > button")

    def speak(self, locale: str) -> None:
        """Chooses that language from the list."""
        self.languages().click()
        self.page.get_by_role("button", name=NAMES[locale], exact=True).click()
        expect(self.languages()).to_have_attribute("aria-expanded", "false")

    def write(self, label: str, text: str) -> None:
        self.page.get_by_label(self.texts[label]).fill(text)

    def see(self, name: str) -> None:
        expect(self.page.get_by_text(self.texts[name]).first).to_be_visible()

    def look(self, name: str) -> None:
        locale, scheme, size = self.case
        look.check(self.page, scheme, self.shots and self.shots / f"{name}-{locale[:2]}-{scheme}-{size}.png")

    def sign_in(self, email: str) -> None:
        self.write("email", email)
        self.write("password_field", PASSWORD)
        self.press("in")
        expect(self.page.get_by_role("navigation")).to_be_visible()

    def sign_out(self) -> None:
        self.press("account_tab")
        self.press("out")
        self.see("to_up")
