#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/24 15:15:40.478418
Revised: 2026/12/26 00:30:55.480367

One preorder from its draft until its units are collected, and one that a buyer declines.

The vendor and one buyer are followed on the screen; the others act through the API.
"""

import urllib.parse
from datetime import UTC, datetime, timedelta

from people import Person
from playwright.sync_api import expect
from walker import PASSWORD, Walk

# what the preorders are called: the one followed, by the walk's number, and by their buyer the one declined and the one
# that waits to be shared out
TITLE, OTHER, WAITING = "Caixa {}", "Outra {}", "Terceira {}"


def write_draft(walk: Walk, title: str) -> None:
    """The vendor writes a preorder in place, and opens it."""
    walk.press("new")
    walk.write("title", title)
    walk.write("price", "12,50")
    walk.write("total", "4")
    walk.write("most", "4")
    walk.look("11-new-preorder")
    walk.press("create")
    walk.press("open_it")
    expect(walk.page.locator("[data-status=open]").first).to_be_visible()


def sign_up(walk: Walk, title: str) -> None:
    """A buyer looks for it, and asks for four."""
    walk.press("preorders_tab")
    walk.write("search", title)
    walk.press("find")
    walk.look("12-browse")
    walk.page.get_by_role("button", name=title, exact=True).click()
    for _ in range(3):
        walk.press("more")
    walk.look("13-preorder")
    walk.press("sign_me_up")
    walk.see("you_asked")
    walk.look("14-signed-up")


def share_out(walk: Walk) -> None:
    """The vendor cancels one sign-up, closes, and shares out the units one way and then the other."""
    walk.press("refresh")
    names = walk.page.locator("article.row").all_inner_texts()
    assert [name.split()[0] for name in names] == ["Iago", "Noa", "Uxía"], names
    walk.page.get_by_role("checkbox", name="Iago").check()
    walk.press("cancel_some")
    walk.write("buyers_note", "Non chega")
    walk.look("15-cancel-one")
    walk.press("yes")
    expect(walk.page.get_by_text(walk.texts["yes"])).to_have_count(0)
    walk.press("close_it")
    walk.see("share")
    walk.see("who")
    confirm = walk.page.get_by_role("button", name=walk.texts["confirm"], exact=True)
    walk.page.get_by_role("radio", name=walk.texts["limited"]).check()
    limit = walk.page.get_by_role("textbox", name=walk.texts["limit"])
    limit.fill("0")
    expect(confirm).to_be_disabled()
    limit.fill("1")
    walk.look("16-limit")
    confirm.click()
    walk.see("one_of_four")
    expect(confirm).to_be_disabled()
    walk.page.get_by_role("radio", name=walk.texts["as_asked"]).check()
    confirm.click()
    walk.see("partly")
    expect(confirm).to_be_disabled()
    walk.look("17-shared-out")


def hand_over(walk: Walk) -> None:
    """Everyone collects, and the vendor finishes the preorder."""
    walk.press("shop_tab")
    walk.see("collect")
    walk.page.get_by_role("checkbox", name=walk.texts["all"]).check()
    walk.press("collect")
    walk.see("collected")
    walk.press("finish_it")
    walk.look("19-finish")
    walk.press("yes")
    expect(walk.page.locator("[data-status=fulfilled]")).to_be_visible()
    walk.look("20-finished")


def closed(vendor: Person, buyer: Person, title: str) -> int:
    """Another preorder, closed, for which `buyer` asked for two units."""
    closes_at = (datetime.now(UTC) + timedelta(days=7)).isoformat()
    terms = {"title": title, "description": "", "total_quantity": None, "max_per_buyer": 2, "closes_at": closes_at}
    terms |= {"unit_price_cents": None, "currency": None, "expected_on": None}
    number = vendor.ask("POST /preorders", terms)["id"]
    vendor.ask(f"POST /preorders/{number}/status", {"status": "open", "note": ""})
    buyer.ask(f"PUT /preorders/{number}/reservation", {"quantity": 2})
    vendor.ask(f"POST /preorders/{number}/status", {"status": "closed", "note": ""})
    return number


def decline(walk: Walk, title: str) -> None:
    """The buyer doesn't want the units after all."""
    walk.press("sign_ups_tab")
    walk.page.get_by_role("button", name=title, exact=True).click()
    walk.see("you_got")
    walk.press("decline")
    walk.look("21-decline")
    walk.press("yes")
    walk.see("too_late")
    walk.press("back")
    walk.see("declined")
    walk.look("22-sign-ups")


def read_notices(walk: Walk, title: str) -> None:
    """The bell counts what happened; an entry leads to its preorder, and the rest are marked read at once."""
    walk.press("bell_5")
    expect(walk.page.get_by_text(walk.texts["now_two"].format(title), exact=True)).to_be_visible()
    entry = walk.page.get_by_role("button").filter(has_text=walk.texts["has_arrived"].format(title))
    expect(entry).to_be_visible()
    walk.look("25-notices")
    entry.click()
    expect(walk.page.get_by_role("heading", name=title, exact=True)).to_be_visible()
    walk.press("bell_4")
    walk.press("read_all")
    walk.press("bell")
    expect(walk.page.locator(".entry.new")).to_have_count(0)
    walk.page.get_by_text(walk.texts["outside"]).click()
    switch = walk.page.get_by_role("checkbox", name=walk.texts["arrive_switch"])
    expect(switch).to_be_checked()
    switch.click()
    expect(switch).not_to_be_checked()
    walk.look("26-notices-read")
    walk.press("preorders_tab")
    walk.press("bell")
    walk.page.get_by_text(walk.texts["outside"]).click()
    expect(switch).not_to_be_checked()


def come_late(walk: Walk, shared: str, title: str) -> None:
    """An account with priority signs up for a preorder that closed, but not for one that is shared out."""
    walk.press("preorders_tab")
    walk.write("search", shared)
    walk.press("find")
    walk.see("none")
    walk.write("search", title)
    walk.press("find")
    walk.page.get_by_role("button", name=title, exact=True).click()
    walk.see("still_time")
    walk.press("more")
    walk.look("23-late")
    walk.press("sign_me_up")
    walk.see("asked_two")
    walk.look("24-late-waits")


def trade(walk: Walk, url: str, vendor: tuple[int, str]) -> None:
    """The vendor is signed in on the shop's screen; at the end the buyer is on theirs."""
    number, vendor_email = vendor
    title, email = TITLE.format(number), f"b{number}@example.org"
    admin = Person(url, "admin@example.org", PASSWORD).sign_in()
    buyer = Person.new(url, email, ("Uxía B", PASSWORD))
    iago = Person.new(url, f"c{number}@example.org", ("Iago", PASSWORD))
    late = Person.new(url, f"d{number}@example.org", ("Noa", PASSWORD))
    admin.ask(f"PATCH /admin/accounts/{late.ask('GET /me')['id']}", {"kind": "priority"})
    write_draft(walk, title)
    walk.sign_out()
    walk.sign_in(email)
    sign_up(walk, title)
    walk.sign_out()
    preorder = iago.ask(f"GET /preorders?search={urllib.parse.quote(title)}")["data"][0]["id"]
    iago.ask(f"PUT /preorders/{preorder}/reservation", {"quantity": 1})
    late.ask(f"PUT /preorders/{preorder}/reservation", {"quantity": 2})
    walk.sign_in(vendor_email)
    walk.press("shop_tab")
    share_out(walk)
    walk.press("order_it")
    walk.press("arrive_it")
    walk.see("finish_it")
    expect(walk.page.get_by_role("button", name=walk.texts["edit"], exact=True)).to_have_count(0)
    walk.look("18-arrived")
    hand_over(walk)
    shop = Person(url, vendor_email, PASSWORD).sign_in()
    other, waiting = OTHER.format(email), WAITING.format(email)
    number = closed(shop, buyer, other)
    shop.ask(f"PUT /preorders/{number}/sharing", {"limit": None})
    closed(shop, iago, waiting)
    walk.sign_out()
    walk.sign_in(email)
    read_notices(walk, title)
    decline(walk, other)
    walk.sign_out()
    walk.sign_in(late.email)
    come_late(walk, other, waiting)
