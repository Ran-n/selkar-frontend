#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 17:33:57.380647
Revised: 2026/12/24 18:12:33.127768

Build the web release: dx's build without this computer's paths, with the app's icon for the tab and the home screen,
the page's colour before anything is drawn, and a service worker that opens it without a connection (sw.js).

The site is left in target/web-site, ready for a host that serves it at the root of an address of its own (browsers
share what a page keeps between every path of one address, and this one keeps a sign-in), and zipped into dist/ with
its `.b3`.

Usage: uv run --no-project --with blake3 --with pillow python packaging/web/build.py [--built]
(--built: use dx's last build)
"""

import json
import logging
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

import blake3
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import release_env  # packaging/, found through the path above
from release_files import ROOT, named, version, write_checksum

APP = ROOT / "crates" / "app" / "selkar"
BUILT = ROOT / "target" / "dx" / "selkar" / "release" / "web"
SITE = ROOT / "target" / "web-site"
ICONS = ROOT / "packaging" / "icons"
# `--ground` in crates/ui/shared/assets/theme.css and dark.css: the page's colour until its stylesheet is in
HEAD = """<meta name="selkar-version" content="{version}">
<meta name="description" content="Sign up for preorders and follow them until they arrive.">
<meta name="theme-color" content="#f4f1ea" media="(prefers-color-scheme: light)">
<meta name="theme-color" content="#191713" media="(prefers-color-scheme: dark)">
<style>html{{background:#191713}}@media(prefers-color-scheme:light){{html{{background:#f4f1ea}}}}
html.light{{background:#f4f1ea}}html.dark{{background:#191713}}</style>
<script>try{{document.documentElement.className=JSON.parse(localStorage.getItem("selkar.device")).theme}}catch{{}}</script>
<link rel="icon" href="favicon.ico" sizes="any">
<link rel="apple-touch-icon" href="icon-180.png">
<link rel="manifest" href="selkar.webmanifest">
"""
MANIFEST = {
    "name": "Selkar",
    "short_name": "Selkar",
    "start_url": "./",
    "display": "standalone",
    "background_color": "#191713",
    "theme_color": "#191713",
    "icons": [
        {"src": f"icon-{size}.png", "sizes": f"{size}x{size}", "type": "image/png", "purpose": "any maskable"}
        for size in (192, 512)
    ],
}


def site_files() -> list[str]:
    """Every file of the site, by its `/`-separated name, in order."""
    return sorted(path.relative_to(SITE).as_posix() for path in SITE.rglob("*") if path.is_file())


def add_icons() -> None:
    """The tab's icon, and the ones a phone's home screen takes."""
    shutil.copyfile(ICONS / "selkar.ico", SITE / "favicon.ico")
    with Image.open(ICONS / "icon.png") as icon:
        for size in (180, 192, 512):
            icon.resize((size, size), Image.Resampling.LANCZOS).save(SITE / f"icon-{size}.png", optimize=True)
    (SITE / "selkar.webmanifest").write_text(json.dumps(MANIFEST, indent=2) + "\n", encoding="utf-8", newline="\n")


def finish_page() -> None:
    """The page's own head and the script that puts the service worker in place."""
    index = SITE / "index.html"
    page = index.read_text(encoding="utf-8")
    if page.count("</head>") != 1 or page.count("</body>") != 1:
        raise SystemExit(f"{index}: dx changed its page (no single </head> and </body>)")
    register = (HERE / "register.js").read_text(encoding="utf-8")
    page = page.replace("</head>", HEAD.format(version=version()) + "</head>")
    page = page.replace("</body>", f"<script>\n{register}</script>\n</body>")
    index.write_text(page, encoding="utf-8", newline="\n")


def add_worker() -> None:
    """sw.js, told every file of this build and a digest of them all."""
    digest, files = blake3.blake3(), site_files()
    for name in files:
        digest.update(name.encode() + b"\0" + (SITE / name).read_bytes())
    build = {"id": digest.hexdigest()[:16], "files": ["./", *(name for name in files if name != "index.html")]}
    worker = f"const BUILD = {json.dumps(build)};\n" + (HERE / "sw.js").read_text(encoding="utf-8")
    (SITE / "sw.js").write_text(worker, encoding="utf-8", newline="\n")


def zip_site() -> Path:
    """The site in one file, its files in a fixed order with fixed times."""
    archive = named("-web.zip")
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as zipped:
        for name in site_files():
            entry = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
            entry.compress_type = zipfile.ZIP_DEFLATED
            zipped.writestr(entry, (SITE / name).read_bytes())
    return archive


def main() -> None:
    """Build the site and its zip."""
    if "--built" not in sys.argv[1:]:
        shutil.rmtree(BUILT, ignore_errors=True)  # dx leaves earlier builds' files there
        command = ["dx", "build", "--platform", "web", "--release", "--debug-symbols", "false"]
        subprocess.run(command, cwd=APP, check=True, env=release_env.release_env() | {"SELKAR_RELEASE_TARGET": "web"})
    shutil.rmtree(SITE, ignore_errors=True)
    shutil.copytree(BUILT / "public", SITE)
    for path in SITE.rglob("*"):
        if path.suffix in {".wasm", ".js"}:
            release_env.scrub(path)
    add_icons()
    finish_page()
    add_worker()
    archive = zip_site()
    release_env.check(SITE)
    write_checksum(archive)
    print(archive)


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(levelname)s %(name)s: %(message)s")
    main()
