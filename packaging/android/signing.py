#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 17:32:20.101099
Revised: 2026/12/27 01:24:16.324745

Sign Android release packages with the key every Selkar package carries: Android installs an update only over a
package signed with the same one, so losing it would cost every phone its app.

The key is `~/.release-keys/selkar-android-release.p12`, alias "selkar"; its password is beside it, encrypted to its
holder's GPG key (`selkar-android-release.pass.gpg`). The password reaches apksigner through the environment, never
the command line or the disk. `SELKAR_ANDROID_TEST_KEY=1` signs with the SDK's debug key instead, for a package that
is only tried on an emulator.
"""

import os
import re
import subprocess
from dataclasses import dataclass
from pathlib import Path

KEYS = Path.home() / ".release-keys"
PASSWORD_AT = "SELKAR_ANDROID_KEY_PASSWORD"


@dataclass(frozen=True)
class Key:
    """A keystore, the key in it and the password of both."""

    store: Path
    alias: str
    password: str


def sdk() -> Path:
    """The Android SDK."""
    return Path(os.environ.get("ANDROID_HOME") or Path.home() / "Android" / "sdk")


def newest(folder: Path) -> Path:
    """The version folder in `folder` with the highest number (as text, 9 would come after 26)."""
    found = [path for path in folder.iterdir() if path.is_dir()] if folder.is_dir() else []
    if not found:
        raise SystemExit(f"nothing is installed in {folder}")
    return max(found, key=lambda path: [int(number) for number in re.findall(r"\d+", path.name)])


def key() -> Key:
    """The release key, or the debug key when a test asks for it."""
    if os.environ.get("SELKAR_ANDROID_TEST_KEY") == "1":
        return Key(Path.home() / ".android" / "debug.keystore", "androiddebugkey", "android")
    store, secret = KEYS / "selkar-android-release.p12", KEYS / "selkar-android-release.pass.gpg"
    if not store.is_file() or not secret.is_file():
        raise SystemExit(f"{store} or its password is missing: only its holder can sign a release")
    command = ["gpg", "--batch", "--quiet", "--pinentry-mode", "error", "--decrypt", str(secret)]
    password = subprocess.run(command, check=True, capture_output=True, text=True).stdout.strip()
    return Key(store, "selkar", password)


def sign_bundle(unsigned: Path, out: Path, with_key: Key) -> None:
    """`unsigned`, a bundle for Google Play, signed as `out`. Play signs what phones get with a key of its own."""
    java = Path(os.environ["JAVA_HOME"]) / "bin" / ("jarsigner.exe" if os.name == "nt" else "jarsigner")
    command = [str(java), "-keystore", str(with_key.store), "-storepass:env", PASSWORD_AT, "-keypass:env", PASSWORD_AT]
    command += ["-signedjar", str(out), str(unsigned), with_key.alias]
    subprocess.run(command, check=True, env={**os.environ, PASSWORD_AT: with_key.password}, stdout=subprocess.DEVNULL)


def sign(unsigned: Path, out: Path, with_key: Key) -> None:
    """`unsigned`, aligned and signed, as `out`."""
    tools = newest(sdk() / "build-tools")
    windows = os.name == "nt"
    aligned = unsigned.with_name("aligned.apk")
    align = [
        str(tools / ("zipalign.exe" if windows else "zipalign")),
        "-f",
        "-P",
        "16",
        "4",
        str(unsigned),
        str(aligned),
    ]
    command = [str(tools / ("apksigner.bat" if windows else "apksigner")), "sign", "--ks", str(with_key.store)]
    command += ["--ks-key-alias", with_key.alias, "--ks-pass", f"env:{PASSWORD_AT}", "--key-pass", f"env:{PASSWORD_AT}"]
    # a v4 signature's .idsig serves only incremental adb installs; a release ships the package alone
    command += ["--v4-signing-enabled", "false", "--out", str(out), str(aligned)]
    try:
        subprocess.run(align, check=True)
        subprocess.run(command, check=True, env={**os.environ, PASSWORD_AT: with_key.password})
    finally:
        aligned.unlink(missing_ok=True)
