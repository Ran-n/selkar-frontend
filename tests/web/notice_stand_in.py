#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/24 15:46:33.986963
Revised: 2026/12/25 17:58:50.335521

The notifications of the stand-in: the list, what is unread, and the kinds turned off.
"""

import itertools
from collections.abc import Callable
from datetime import UTC, datetime
from typing import Any

Answer = tuple[int, Any, str | None]


def now() -> str:
    return datetime.now(UTC).isoformat().replace("+00:00", "Z")


class Notices:
    """What each account was told. `whole` answers a preorder by its number."""

    def __init__(self, whole: Callable[[int], dict]) -> None:
        self.whole = whole
        self.entries: list[dict] = []
        self.phones: dict[int, str] = {}
        self.muted: dict[int, list[str]] = {}
        self.numbers = itertools.count(1)

    def tell(self, account: int, kind: str, preorder: int | None = None, quantity: int | None = None) -> None:
        entry = {"id": next(self.numbers), "account": account, "kind": kind, "preorder": preorder}
        self.entries.append(entry | {"quantity": quantity, "created_at": now(), "read_at": None})

    def answer(self, route: str, body: dict, account: int) -> Answer:
        """Answers /me/notifications and /me/push-opt-outs."""
        mine = [entry for entry in self.entries if entry["account"] == account]
        unread = [entry for entry in mine if entry["read_at"] is None]
        match route:
            case "GET /me/notifications":
                shown = [
                    entry | {"preorder": entry["preorder"] and self.whole(entry["preorder"])}
                    for entry in reversed(mine)
                ]
                return 200, {"data": shown}, None
            case "GET /me/notifications/unread":
                return 200, {"count": len(unread)}, None
            case "POST /me/notifications/read":
                for entry in unread:
                    if entry["id"] in body.get("ids", []) or entry["id"] <= body.get("through", 0):
                        entry["read_at"] = now()
                return 204, None, None
            case "PUT /me/push-device":
                self.phones[account] = body["token"]
                return 204, None, None
            case "PUT /me/push-opt-outs":
                self.muted[account] = body["kinds"]
        return 200, {"kinds": self.muted.get(account, [])}, None
