"""What every screen must keep to, whatever is on it."""

from pathlib import Path

from playwright.sync_api import Page

MIN_CONTRAST = 4.5
# Luminance contrast of an element's text against the nearest painted background behind it.
_CONTRAST = """el => {
  const rgb = c => c.match(/[\\d.]+/g).map(Number);
  const light = c => { const [r, g, b] = rgb(c).map(v => { v /= 255;
    return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }); return 0.2126*r + 0.7152*g + 0.0722*b; };
  let back = el;
  while (back.parentElement && getComputedStyle(back).backgroundColor === 'rgba(0, 0, 0, 0)') back = back.parentElement;
  const [a, b] = [light(getComputedStyle(el).color), light(getComputedStyle(back).backgroundColor)].sort((x, y) => y - x);
  return (a + 0.05) / (b + 0.05);
}"""


def check(page: Page, scheme: str, shot: Path | None) -> None:
    """The ground matches the scheme, every text can be read on it, and nothing sticks out sideways."""
    page.mouse.move(0, 0)
    ground = page.evaluate("getComputedStyle(document.body).backgroundColor")
    is_dark = sum(int(part) for part in ground[4:-1].split(",")) < 3 * 128
    assert is_dark == (scheme == "dark"), f"{scheme}: the ground is {ground}"
    for text in page.locator("h1, h2, p, button, label span, small, input, textarea").all():
        contrast = text.evaluate(_CONTRAST)
        assert contrast >= MIN_CONTRAST, f"{scheme}: {text.evaluate('el => el.outerHTML')} has contrast {contrast:.2f}"
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth"), "the page scrolls sideways"
    if shot:
        page.screenshot(path=shot, full_page=True)
