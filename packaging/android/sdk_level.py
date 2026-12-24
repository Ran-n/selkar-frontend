#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/13 21:15:13.291207
Revised: 2026/12/24 18:12:33.000541

The Android API level the app is built against and targets, in the Gradle project dx generated (dx 0.7.10 writes
API 34 and the Android Gradle plugin 8.7.0, which knows API levels up to 35).

Play Protect warns about an app that targets more than two levels below the phone's Android ("built for an older
version of Android", https://developers.google.com/android/play-protect/warning-dev-guidance), so the app targets
the newest stable level, and the plugin is raised to a version that builds against it. Targeting 35 and up also
means: the page is drawn edge to edge (MainActivity pads it clear of the system bars and the keyboard), and on
Android 16 the back key reaches the app only through the back dispatcher (MainActivity's callback).
"""

import re
from pathlib import Path

API_LEVEL = 36
# Android 9: what dx links the program for, so an older phone may lack a function it calls
OLDEST = 28
# the Android Gradle plugin: 8.9.1 is the first to build against API 36 without a warning
GRADLE_PLUGIN = "8.13.0"
APP_BUILD = Path("app") / "build.gradle.kts"
ROOT_BUILD = Path("build.gradle.kts")

MANIFEST = Path("app") / "src" / "main" / "AndroidManifest.xml"


def take_theme_overlays(manifest: Path) -> None:
    """Has the activity take a theme overlay going on or off in place (new wallpaper colours, the navigation style, and
    Android's own just after a boot), as it takes every other change: being made again would end the app. Android tells
    of it since long ago, but only API 36 has a name for it."""
    text = manifest.read_text(encoding="utf-8")
    if "assetsPaths" in text:
        return
    if text.count('android:configChanges="') != 1:
        raise SystemExit(f"{manifest}: no single configChanges")
    named = text.replace('android:configChanges="', 'android:configChanges="assetsPaths|')
    manifest.write_text(named, encoding="utf-8")


def raise_sdk(gradle_project: Path) -> None:
    """Sets `compileSdk` and `targetSdk` to API_LEVEL, `minSdk` to OLDEST and the plugin to GRADLE_PLUGIN in `gradle_project`."""
    app = gradle_project / APP_BUILD
    text = app.read_text(encoding="utf-8")
    for key in ("compileSdk", "targetSdk"):
        text, found = re.subn(rf"\b{key}\s*=\s*\d+", f"{key} = {API_LEVEL}", text)
        if found != 1:
            raise SystemExit(f"{app}: no single {key} line: dx changed its Gradle project")
    text, found = re.subn(r"\bminSdk\s*=\s*\d+", f"minSdk = {OLDEST}", text)
    if found != 1:
        raise SystemExit(f"{app}: no single minSdk line: dx changed its Gradle project")
    app.write_text(text, encoding="utf-8")
    take_theme_overlays(gradle_project / MANIFEST)
    root = gradle_project / ROOT_BUILD
    text, found = re.subn(
        r'classpath\("com\.android\.tools\.build:gradle:[^"]+"\)',
        f'classpath("com.android.tools.build:gradle:{GRADLE_PLUGIN}")',
        root.read_text(encoding="utf-8"),
    )
    if found != 1:
        raise SystemExit(f"{root}: no Android Gradle plugin line: dx changed its Gradle project")
    root.write_text(text, encoding="utf-8")
