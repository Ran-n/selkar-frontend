#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/24 17:08:55.670793
Revised: 2026/12/25 16:07:40.823023

Draw the app's icon files from icon.svg, the loaded cart its name speaks of. The app's first screen shows the
same drawing, and the name beside it from wordmark.svg (crates/ui/shared/src/entrance.rs).

Writes `packaging/icons/icon.png` (1024 px, the cart inside the circle every Android launcher keeps) and
`packaging/icons/selkar.ico` (the cart filling it, for Windows and the browser's tab), and About's small copy.

Run it after a change to icon.svg: uv run --no-project --with playwright --with pillow python packaging/icons/draw.py
"""

import io
from pathlib import Path

from PIL import Image
from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent
ABOUT = HERE.parents[1] / "crates" / "ui" / "settings" / "assets" / "icon.png"
BACKGROUND = "#1d3b2f"  # `--brand` in crates/ui/shared/assets/theme.css
SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]


def cart() -> Image.Image:
    """The cart alone, on nothing, cut to its edges."""
    drawing = (HERE / "icon.svg").read_text(encoding="utf-8")
    with sync_playwright() as p:
        browser = p.chromium.launch()
        page = browser.new_page(viewport={"width": 2048, "height": 2048})
        page.set_content(f"<!DOCTYPE html><style>*{{margin:0}}svg{{display:block;width:2048px}}</style>{drawing}")
        shot = page.locator("svg").screenshot(omit_background=True)
        browser.close()
    picture = Image.open(io.BytesIO(shot)).convert("RGBA")
    return picture.crop(picture.getchannel("A").getbbox())


def on_square(figure: Image.Image, size: int, part: float) -> Image.Image:
    """The figure in the middle of a square, its longer side taking `part` of it."""
    scale = size * part / max(figure.size)
    small = figure.resize((round(figure.width * scale), round(figure.height * scale)), Image.Resampling.LANCZOS)
    square = Image.new("RGBA", (size, size), BACKGROUND)
    square.alpha_composite(small, ((size - small.width) // 2, (size - small.height) // 2))
    return square.convert("RGB")


def main() -> None:
    """Draw them all."""
    figure = cart()
    on_square(figure, 1024, 0.56).save(HERE / "icon.png", optimize=True)
    on_square(figure, 256, 0.88).save(HERE / "selkar.ico", sizes=[(s, s) for s in SIZES])
    on_square(figure, 216, 0.74).save(ABOUT, optimize=True)


if __name__ == "__main__":
    main()
