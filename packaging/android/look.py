#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 17:32:19.885382
Revised: 2026/12/24 17:23:38.846580

What the phone shows of the app outside its page, put into the Gradle project dx generated (dx 0.7.10 writes its own
launcher icon on every build and has no setting for either):

- the launcher icon, from packaging/icons/icon.png: one picture for launchers before Android 8, and an adaptive icon
  for the rest, the same picture over its background's colour (the cart stays inside the circle launchers cut);
- the theme `Selkar`, named in the manifest: Android draws its window background behind the icon while the app starts,
  and it shows through the web view until the page's first frame, so it is the page's own colour, night or day.
"""

from pathlib import Path

from PIL import Image

ICON = Path(__file__).resolve().parents[1] / "icons" / "icon.png"
RES = Path("app") / "src" / "main" / "res"
# density -> its scale over mdpi (48 dp launcher icon, 108 dp adaptive layer)
DENSITIES = {"mdpi": 1.0, "hdpi": 1.5, "xhdpi": 2.0, "xxhdpi": 3.0, "xxxhdpi": 4.0}
LEGACY_DP, LAYER_DP = 48, 108
# `--ground` in crates/ui/shared/assets/dark.css and theme.css
NIGHT, DAY = "#191713", "#f4f1ea"
# dx's adaptive layers, unused once ours is in. The older icon keeps dx's own name, so dx's next build writes over it
# instead of leaving a second ic_launcher beside it, which Gradle refuses.
DX_ICON = ("drawable/ic_launcher_background.xml", "drawable-v24/ic_launcher_foreground.xml")

ADAPTIVE = """<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@color/selkar_launcher" />
    <foreground android:drawable="@mipmap/ic_launcher_foreground" />
</adaptive-icon>
"""

DX_THEME = "@style/Theme.AppCompat.DayNight.NoActionBar"  # the manifest's, which dx builds with before this runs
THEME = """<?xml version="1.0" encoding="utf-8"?>
<resources>
    <style name="Selkar" parent="@style/Theme.AppCompat.DayNight.NoActionBar">
        <item name="android:windowBackground">@color/selkar_window</item>
    </style>
</resources>
"""


def colours(**values: str) -> str:
    """A resource file naming each colour."""
    lines = "".join(f'    <color name="{name}">{value}</color>\n' for name, value in values.items())
    return f'<?xml version="1.0" encoding="utf-8"?>\n<resources>\n{lines}</resources>\n'


def save(out: Path, size: int) -> None:
    """The icon at `size` px, in the format `out`'s suffix names."""
    with Image.open(ICON) as icon:
        scaled = icon.convert("RGB").resize((size, size), Image.Resampling.LANCZOS)
    scaled.save(out, lossless=True) if out.suffix == ".webp" else scaled.save(out, optimize=True)


def install_look(gradle_project: Path) -> None:
    """Replaces dx's icon and adds the theme in `gradle_project`."""
    res = gradle_project / RES
    if not (res / "mipmap-anydpi-v26" / "ic_launcher.xml").exists():
        raise SystemExit(f"{res} has no mipmap-anydpi-v26/ic_launcher.xml: dx changed its launcher icon")
    for name in DX_ICON:
        (res / name).unlink(missing_ok=True)
    for density, scale in DENSITIES.items():
        save(res / f"mipmap-{density}" / "ic_launcher.webp", round(LEGACY_DP * scale))
        save(res / f"mipmap-{density}" / "ic_launcher_foreground.png", round(LAYER_DP * scale))
    (res / "mipmap-anydpi-v26" / "ic_launcher.xml").write_text(ADAPTIVE, encoding="utf-8")
    manifest = gradle_project / "app" / "src" / "main" / "AndroidManifest.xml"
    text = manifest.read_text(encoding="utf-8")
    if DX_THEME not in text and "@style/Selkar" not in text:
        raise SystemExit(f"{manifest} names another theme than {DX_THEME}")
    manifest.write_text(text.replace(DX_THEME, "@style/Selkar"), encoding="utf-8")
    (res / "values" / "selkar_theme.xml").write_text(THEME, encoding="utf-8")
    (res / "values" / "selkar_colours.xml").write_text(
        colours(selkar_window=DAY, selkar_launcher=NIGHT), encoding="utf-8"
    )
    (res / "values-night").mkdir(exist_ok=True)
    (res / "values-night" / "selkar_colours.xml").write_text(colours(selkar_window=NIGHT), encoding="utf-8")
