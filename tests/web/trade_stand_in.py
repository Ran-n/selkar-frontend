#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/24 15:15:40.521047
Revised: 2026/12/25 17:58:50.485249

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
OPEN = ("requested", "granted", "refused")


def error(status: int, code: str) -> Answer:
    return status, {"error": {"code": code, "message": code}}, None


def now() -> str:
    return datetime.now(UTC).isoformat().replace("+00:00", "Z")


def dealt(left: int, hands: list[dict], limit: int | None) -> dict[int, int]:
    """The units of each sign-up, in the order of `hands`: a unit at a time up to `limit`, or all of each in turn."""
    units = {hand["id"]: 0 for hand in hands}
    if limit is None:
        for hand in hands:
            units[hand["id"]] = min(left, hand["requested_quantity"])
            left -= units[hand["id"]]
        return units
    for most in range(1, limit + 1):
        for hand in hands:
            if left and hand["requested_quantity"] >= most:
                units[hand["id"]] += 1
                left -= 1
    return units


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
            whole = [each | {"preorder": self.shown(each["preorder"], None, account)} for each in reversed(mine)]
            return 200, {"data": whole}, None
        shop = next((shop["id"] for shop in self.shops.values() if shop["account"] == account["id"]), None)
        _, _, number, *rest = path.split("/") if path != "/preorders" else ("", "", None)
        if number is None:
            return self.write(body, shop) if verb == "POST" else self.listed(query, shop, account)
        preorder = self.preorders[int(number)]
        action = f"{verb} {'/'.join(rest)}".strip()
        if action in {"GET", "PATCH"}:
            has_new_total = preorder["total_quantity"] != body.get("total_quantity", preorder["total_quantity"])
            preorder.update(body)
            if has_new_total:
                self.share_again(preorder)
            return 200, self.shown(preorder["id"], shop, account), None
        if action == "GET history":
            return 200, {"data": self.history[preorder["id"]]}, None
        if rest[0] == "reservation":
            return self.buyer(action, preorder, body, account)
        return self.vendor(action, preorder, body)

    def write(self, body: dict, shop: int) -> Answer:
        number = next(self.numbers)
        self.preorders[number] = body | {"id": number, "vendor": shop, "status": "draft", "sharing": None}
        self.history[number] = []
        return 201, self.shown(number, shop), None

    def listed(self, query: dict[str, str], shop: int | None, account: dict) -> Answer:
        def is_wanted(each: dict) -> bool:
            return (
                (each["vendor"] == shop or self.history[each["id"]] != [])
                and each["status"] in query.get("status", each["status"]).split(",")
                and query.get("vendor", str(each["vendor"])) == str(each["vendor"])
                and query.get("search", "").lower() in each["title"].lower()
            )

        found = [self.shown(each["id"], shop, account) for each in reversed(self.preorders.values()) if is_wanted(each)]
        if "can_sign_up" in query:
            found = [each for each in found if each["can_sign_up"]]
        return 200, {"data": found}, None

    def held(self, number: int) -> list[dict]:
        return [each for each in self.sign_ups.values() if each["preorder"] == number and each["status"] in LIVE]

    def can_sign_up(self, preorder: dict, account: dict) -> bool:
        is_late = preorder["status"] == "closed" and preorder["sharing"] is None and account["kind"] == "priority"
        return preorder["status"] == "open" or is_late

    def shown(self, number: int, shop: int | None, account: dict | None = None) -> dict:
        preorder, held = self.preorders[number], self.held(number)
        granted = sum(each["granted_quantity"] or 0 for each in held)
        shown = {name: value for name, value in preorder.items() if name != "sharing"} | {
            "vendor": {"id": preorder["vendor"], "name": self.shops[preorder["vendor"]]["name"]},
            "requested_quantity": sum(each["requested_quantity"] for each in held),
            "granted_quantity": granted,
            "can_sign_up": account is not None and self.can_sign_up(preorder, account),
        }
        if preorder["vendor"] == shop:
            shown |= {"next_statuses": NEXT.get(preorder["status"], []), "sharing": preorder["sharing"]}
        return shown

    def buyer(self, action: str, preorder: dict, body: dict, account: dict) -> Answer:
        mine = next((each for each in self.held(preorder["id"]) if each["buyer_account"] == account["id"]), None)
        if action == "PUT reservation":
            if not self.can_sign_up(preorder, account):
                return error(409, "sign_ups_closed")
            if mine is None:
                number = next(self.numbers)
                mine = {"id": number, "preorder": preorder["id"], "buyer_account": account["id"], "note": None}
                mine |= {"created_at": now()}
                self.sign_ups[number] = mine
            mine |= {"requested_quantity": body["quantity"], "granted_quantity": None, "status": "requested"}
        elif mine is None:
            return error(404, "not_found")
        elif action == "DELETE reservation":
            mine["status"] = "cancelled_by_buyer"
        elif action == "POST reservation/decline":
            mine["status"] = "declined_by_buyer"
            self.tell(self.shops[preorder["vendor"]]["account"], "declined", preorder["id"])
            self.share_again(preorder)
        return 200, mine, None

    def vendor(self, action: str, preorder: dict, body: dict) -> Answer:
        held = self.held(preorder["id"])
        if action == "GET reservations":
            names = {each["id"]: each["display_name"] for each in self.accounts.values()}
            fields = ("id", "preorder", "requested_quantity", "granted_quantity", "status", "note")
            mine = [each for each in self.sign_ups.values() if each["preorder"] == preorder["id"]]
            told = [
                {field: each[field] for field in fields} | {"buyer_name": names[each["buyer_account"]]} for each in mine
            ]
            return 200, {"data": sorted(told, key=lambda each: each["buyer_name"].casefold())}, None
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
        if action == "PUT sharing":
            preorder["sharing"] = body
            self.share_again(preorder)
        else:
            for number in body["reservations"]:
                self.sign_ups[number] |= {"status": body["status"], "note": body["note"] or None}
                if body["status"] != "collected":
                    self.tell(self.sign_ups[number]["buyer_account"], "sign_up_cancelled", preorder["id"])
            if body["status"] != "collected":
                self.share_again(preorder)
        return 204, None, None

    def share_again(self, preorder: dict) -> None:
        """Works the shares out, with priority first, and tells whoever's changed."""
        if preorder["sharing"] is None or preorder["status"] not in ("closed", "ordered"):
            return
        kinds = {account["id"]: account["kind"] for account in self.accounts.values()}
        hands = [each for each in self.held(preorder["id"]) if each["status"] in OPEN]
        hands.sort(key=lambda each: kinds[each["buyer_account"]] != "priority")
        total = preorder["total_quantity"]
        left = sum(each["requested_quantity"] for each in hands) if total is None else total
        units = dealt(left, hands, preorder["sharing"]["limit"])
        for each in hands:
            before, each["granted_quantity"] = each["granted_quantity"], units[each["id"]]
            each["status"] = "granted" if each["granted_quantity"] else "refused"
            if before is None:
                self.tell(each["buyer_account"], granted_kind(each), preorder["id"])
            elif before != each["granted_quantity"]:
                self.tell(each["buyer_account"], "share_changed", preorder["id"], each["granted_quantity"])
