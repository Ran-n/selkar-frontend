#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/24 15:15:40.431769
Revised: 2026/12/24 15:15:40.431769

Accounts that act through the API, for what a walk needs around the person it follows.
"""

import json
import urllib.request
from http.cookies import SimpleCookie

COOKIE = "__Host-selkar"


class Person:
    """An account on the site at `url`, signed in."""

    def __init__(self, url: str, email: str, password: str) -> None:
        self.url, self.cookie = url, ""
        self.email, self.password = email, password

    @classmethod
    def new(cls, url: str, email: str, names: tuple[str, str]) -> "Person":
        """A new account with that display name and password."""
        name, password = names
        person = cls(url, email, password)
        person.ask("POST /accounts", {"email": email, "display_name": name, "password": password})
        return person.sign_in()

    def sign_in(self) -> "Person":
        self.ask("POST /sessions", {"email": self.email, "password": self.password, "keep": "cookie"})
        return self

    def ask(self, route: str, body: dict | None = None) -> dict:
        method, path = route.split(" ")
        data = None if body is None else json.dumps(body).encode()
        headers = {"Content-Type": "application/json", "Cookie": self.cookie}
        request = urllib.request.Request(f"{self.url}/api/v1{path}", data, headers, method=method)
        with urllib.request.urlopen(request, timeout=10) as answer:
            if kept := SimpleCookie(answer.headers["Set-Cookie"] or "").get(COOKIE):
                self.cookie = f"{COOKIE}={kept.value}"
            return json.loads(answer.read() or "{}")
