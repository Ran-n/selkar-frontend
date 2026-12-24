#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/24 15:15:40.521047
Revised: 2026/12/24 16:05:15.886476

The preorders of the stand-in: just enough of the backend's rules (docs/api.md there) to walk through the app.
"""

import itertools
from collections.abc import Callable
from datetime import UTC, datetime
from typing import Any

Answer = tuple[int, Any, str | None]
NEXT = {
    "draft": ["open", "cancelled"],
    "open": ["closed", "cancelled"],
    "closed": ["ordered", "cancelled"],
    "ordered": ["arrived", "cancelled"],
    "arrived": ["fulfilled", "cancelled"],
}
LIVE = ("requested", "granted", "refused", "collected")
LATE = ("closed", "ordered", "arrived")


def error(status: int, code: str) -> Answer:
    return status, {"error": {"code": code, "message": code}}, None


def now() -> str:
    return datetime.now(UTC).isoformat().replace("+00:00", "Z")


def granted_kind(sign_up: dict) -> str:
    if not sign_up["granted_quantity"]:
        return "refused"
    return "granted" if sign_up["granted_quantity"] == sign_up["requested_quantity"] else "granted_partly"


class Trade:
    """Preorders and sign-ups. `shops` belong to the accounts in `stand_in.py`."""

    def __init__(self, shops: dict[int, dict], accounts: dict[str, dict], tell: Callable[..., None]) -> None:
        self.shops, self.accounts, self.tell = shops, accounts, tell
        self.preorders: dict[int, dict] = {}
        self.history: dict[int, list[dict]] = {}
        self.sign_ups: dict[int, dict] = {}
        self.numbers = itertools.count(1)

    def answer(self, route: str, query: dict[str, str], body: dict, account: dict) -> Answer:
        """Answers the routes under /preorders and /me/reservations."""
        verb, _, path = route.partition(" ")
        if path == "/me/reservations":
            mine = [each for each in self.sign_ups.values() if each["buyer_account"] == account["id"]]
            whole = [each | {"preorder": self.shown(each["preorder"], None)} for each in reversed(mine)]
            return 200, {"data": whole}, None
        shop = next((shop["id"] for shop in self.shops.values() if shop["account"] == account["id"]), None)
        _, _, number, *rest = path.split("/") if path != "/preorders" else ("", "", None)
        if number is None:
            return self.write(body, shop) if verb == "POST" else self.listed(query, shop)
        preorder = self.preorders[int(number)]
        action = f"{verb} {'/'.join(rest)}".strip()
        if action in {"GET", "PATCH"}:
            preorder.update(body)
            return 200, self.shown(preorder["id"], shop), None
        if action == "GET history":
            return 200, {"data": self.history[preorder["id"]]}, None
        if rest[0] == "reservation":
            return self.buyer(action, preorder, body, account)
        return self.vendor(action, preorder, body)

    def write(self, body: dict, shop: int) -> Answer:
        number = next(self.numbers)
        self.preorders[number] = body | {"id": number, "vendor": shop, "status": "draft"}
        self.history[number] = []
        return 201, self.shown(number, shop), None

    def listed(self, query: dict[str, str], shop: int | None) -> Answer:
        def is_wanted(each: dict) -> bool:
            return (
                (each["vendor"] == shop or self.history[each["id"]] != [])
                and each["status"] in query.get("status", each["status"]).split(",")
                and query.get("vendor", str(each["vendor"])) == str(each["vendor"])
                and query.get("search", "").lower() in each["title"].lower()
            )

        found = [self.shown(each["id"], shop) for each in reversed(self.preorders.values()) if is_wanted(each)]
        return 200, {"data": found}, None

    def held(self, number: int) -> list[dict]:
        return [each for each in self.sign_ups.values() if each["preorder"] == number and each["status"] in LIVE]

    def shown(self, number: int, shop: int | None) -> dict:
        preorder, held = self.preorders[number], self.held(number)
        granted = sum(each["granted_quantity"] or 0 for each in held)
        shown = preorder | {
            "vendor": {"id": preorder["vendor"], "name": self.shops[preorder["vendor"]]["name"]},
            "requested_quantity": sum(each["requested_quantity"] for each in held),
            "granted_quantity": granted,
        }
        if preorder["vendor"] == shop:
            over = max(0, granted - (preorder["total_quantity"] or granted))
            shown |= {"next_statuses": NEXT.get(preorder["status"], []), "over_stock_quantity": over}
        return shown

    def buyer(self, action: str, preorder: dict, body: dict, account: dict) -> Answer:
        mine = next((each for each in self.held(preorder["id"]) if each["buyer_account"] == account["id"]), None)
        is_late = account["kind"] == "priority" and preorder["status"] in LATE
        if action == "PUT reservation":
            if preorder["status"] != "open" and not is_late:
                return error(409, "sign_ups_closed")
            if mine is None:
                number = next(self.numbers)
                mine = {"id": number, "preorder": preorder["id"], "buyer_account": account["id"], "note": None}
                mine |= {"created_at": now(), "had_priority": account["kind"] == "priority"}
                self.sign_ups[number] = mine
            granted = body["quantity"] if is_late else None
            mine |= {"requested_quantity": body["quantity"], "granted_quantity": granted}
            mine["status"] = "granted" if is_late else "requested"
            if is_late:
                self.tell(self.shops[preorder["vendor"]]["account"], "late_priority", preorder["id"])
        elif mine is None:
            return error(404, "not_found")
        elif action == "DELETE reservation":
            mine["status"] = "cancelled_by_buyer"
        elif action == "POST reservation/decline":
            mine["status"] = "declined_by_buyer"
            self.tell(self.shops[preorder["vendor"]]["account"], "declined", preorder["id"])
        return 200, mine, None

    def vendor(self, action: str, preorder: dict, body: dict) -> Answer:
        held = self.held(preorder["id"])
        if action == "GET reservations":
            names = {each["id"]: each["display_name"] for each in self.accounts.values()}
            buyers = [each for each in self.sign_ups.values() if each["preorder"] == preorder["id"]]
            named = [{"id": each["buyer_account"], "display_name": names[each["buyer_account"]]} for each in buyers]
            return (
                200,
                {"data": [each | {"buyer_account": name} for each, name in zip(buyers, named, strict=True)]},
                None,
            )
        if action == "POST status":
            if body["status"] == "ordered" and any(each["status"] == "requested" for each in held):
                return error(409, "undecided")
            preorder["status"] = body["status"]
            change = {"status": body["status"], "note": body["note"] or None, "changed_at": now()}
            self.history[preorder["id"]].append(change)
            for each in held:
                if each["status"] == "granted" and body["status"] in ("ordered", "arrived"):
                    self.tell(each["buyer_account"], body["status"], preorder["id"])
            return 200, self.shown(preorder["id"], preorder["vendor"]), None
        if action == "PUT allocation":
            grants = {each["reservation"]: each["quantity"] for each in body["grants"]}
            if sum(grants.values()) > (preorder["total_quantity"] or sum(grants.values())):
                return error(409, "over_stock")
            for each in held:
                each["granted_quantity"] = grants[each["id"]]
                each["status"] = "granted" if grants[each["id"]] else "refused"
                self.tell(each["buyer_account"], granted_kind(each), preorder["id"])
        else:
            for number in body["reservations"]:
                self.sign_ups[number] |= {"status": body["status"], "note": body["note"] or None}
                if body["status"] != "collected":
                    self.tell(self.sign_ups[number]["buyer_account"], "sign_up_cancelled", preorder["id"])
        return 200, {"data": []}, None
