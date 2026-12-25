#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/24 14:19:15.605211
Revised: 2026/12/25 17:58:50.376903

A stand-in for selkar-backend, in memory: just enough of its API (docs/api.md there) to walk through the app.
"""

import itertools
import re
from typing import Any

from notice_stand_in import Notices
from trade_stand_in import Trade

Answer = tuple[int, Any, str | None]  # status, body, session cookie to set ("" ends it)
COOKIE = "__Host-selkar"
_FIELDS = ("id", "email", "display_name", "is_admin")


def _error(status: int, code: str) -> Answer:
    return status, {"error": {"code": code, "message": code}}, None


class StandIn:
    """The accounts and shops. The account `admin@example.org` is an admin from the start."""

    def __init__(self) -> None:
        self.accounts: dict[str, dict] = {}
        self.sessions: dict[str, str] = {}
        self.shops: dict[int, dict] = {}
        self.numbers = itertools.count(1)
        self.notices = Notices(lambda number: self.trade.shown(number, None))
        self.trade = Trade(self.shops, self.accounts, self.notices.tell)

    def answer(self, route: str, query: dict[str, str], body: dict, session: str) -> Answer:
        """Answers `"METHOD /path"` under /api/v1."""
        if route == "GET /health":
            return 200, {"status": "ok"}, None
        if route == "POST /accounts":
            return self.sign_up(body)
        if route == "POST /sessions":
            return self.sign_in(body)
        account = self.accounts.get(self.sessions.get(session, ""))
        if account is None:
            return _error(401, "signed_out")
        if route.startswith("DELETE /sessions"):
            del self.sessions[session]
            return 204, None, ""
        if " /admin/" in route:
            return self.admin(route, query, body) if account["is_admin"] else _error(403, "forbidden")
        if "/me/notifications" in route or "/me/push-" in route:
            return self.notices.answer(route, body, account["id"])
        if "reservation" in route or "/preorders" in route:
            return self.trade.answer(route, query, body, account)
        return self.own(route, body, account)

    def sign_up(self, body: dict) -> Answer:
        email = body["email"].strip().lower()
        if "@" not in email:
            return _error(422, "invalid_email")
        if len(body["password"]) < 12:
            return _error(422, "invalid_password")
        if email in self.accounts:
            return _error(409, "email_taken")
        new = {"id": next(self.numbers), "kind": "standard", "is_admin": email == "admin@example.org"}
        self.accounts[email] = body | new | {"email": email}
        return 201, self.shown(self.accounts[email]), None

    def sign_in(self, body: dict) -> Answer:
        email = body["email"].strip().lower()
        if self.accounts.get(email, {}).get("password") != body["password"]:
            return _error(401, "wrong_credentials")
        token = f"session-{next(self.numbers)}"
        self.sessions[token] = email
        account = {"account": self.shown(self.accounts[email])}
        # an app keeps the token itself, the web gets a cookie
        return (201, account | {"token": token}, None) if body.get("keep") == "token" else (201, account, token)

    def own(self, route: str, body: dict, account: dict) -> Answer:
        shop = next((shop for shop in self.shops.values() if shop["account"] == account["id"]), None)
        if route == "GET /me":
            return 200, self.shown(account), None
        if route == "GET /me/vendor":
            return (200, shop, None) if shop else _error(404, "not_found")
        if not body.get("name", "").strip():
            return _error(422, "invalid_name")
        if shop is None:
            number = next(self.numbers)
            shop = {"id": number, "account": account["id"], "status": "pending", "status_note": None}
            self.shops[number] = shop
        elif shop["status"] == "rejected":
            shop["status"] = "pending"
        else:
            shop.update(name=body["name"].strip(), description=body["description"].strip())
            return 200, shop, None
        for admin in self.accounts.values():
            if admin["is_admin"]:
                self.notices.tell(admin["id"], "new_application")
        shop.update(name=body["name"].strip(), description=body["description"].strip())
        return 200, shop, None

    def admin(self, route: str, query: dict[str, str], body: dict) -> Answer:
        if route == "GET /admin/vendors":
            return 200, {"data": [shop for shop in self.shops.values() if shop["status"] == query["status"]]}, None
        if route == "GET /admin/accounts":
            account = self.accounts.get(query["email"].strip().lower())
            return (200, self.whole(account), None) if account else _error(404, "not_found")
        number = int(re.search(r"\d+", route)[0])
        if "/vendors/" in route:
            self.shops[number].update(status=body["status"], status_note=body["note"] or None)
            self.notices.tell(self.shops[number]["account"], f"shop_{body['status']}")
            return 200, self.shops[number], None
        account = next(account for account in self.accounts.values() if account["id"] == number)
        account["kind"] = body["kind"]
        return 200, self.whole(account), None

    @staticmethod
    def shown(account: dict) -> dict:
        return {field: account[field] for field in _FIELDS}

    @classmethod
    def whole(cls, account: dict) -> dict:
        """As admins see it."""
        return cls.shown(account) | {"kind": account["kind"]}
