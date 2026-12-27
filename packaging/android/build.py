#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 17:32:20.156370
Revised: 2026/12/27 06:05:56.334912

Build the Android packages of a release into dist/: one for each kind of processor and one that holds them all.

dx 0.7.10 builds one kind of processor at a time into one Gradle project, writes `versionCode = 1` and signs nothing.
So this runs dx once for each, keeps each library, puts in the app's icon, theme and API level, and runs Gradle once
for each package. The program is told which file it came as (SELKAR_RELEASE_TARGET), so its updater fetches the same.

The version code is major, minor and patch, two digits each, then four for the kind of package. The one that holds them
all is the highest: Android refuses a lower code than the installed one, so it installs over any other of its version.

Usage: uv run --no-project --with blake3 --with pillow python packaging/android/build.py [ABI...]
With one or more ABIs (x86_64), only their own packages are made, for a try on an emulator.
With --play it makes only the bundle for Google Play instead: Play updates its apps itself and forbids them to, so the
program has no updater and doesn't ask for the permission to install. It is uploaded to Play, never to a release.
"""

import logging
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import release_env  # packaging/, found through the path above
from look import install_look
from release_files import DIST, named, version, write_checksum
from sdk_level import raise_sdk
from signing import KEYS, Key, key, newest, sdk, sign, sign_bundle

ROOT = HERE.parents[1]
APP = ROOT / "crates" / "app" / "selkar"
PROJECT = ROOT / "target" / "dx" / "selkar" / "release" / "android" / "app"
MAIN = PROJECT / "app" / "src" / "main"
STAGE = ROOT / "target" / "android-release"
TRIPLES = {
    "arm64-v8a": "aarch64-linux-android",
    "armeabi-v7a": "armv7-linux-androideabi",
    "x86_64": "x86_64-linux-android",
}
KIND = {"armeabi-v7a": 1000, "arm64-v8a": 2000, "x86_64": 4000, "universal": 5000}
INSTALLING = "android.permission.REQUEST_INSTALL_PACKAGES"
_log = logging.getLogger("packaging.android.build")


def version_code(of: str, kind: str) -> int:
    """1.5.0 for arm64-v8a: 105002000."""
    match = re.fullmatch(r"(\d+)\.(\d+)\.(\d+)", of)
    if not match:
        raise SystemExit(f"version {of}: expected MAJOR.MINOR.PATCH")
    major, minor, patch = map(int, match.groups())
    if minor > 99 or patch > 99:
        raise SystemExit(f"version {of}: minor and patch must stay below 100")
    return (major * 10_000 + minor * 100 + patch) * 10_000 + KIND[kind]


def build_env() -> dict[str, str]:
    """This process's environment with the paths mapped away and the toolchain named."""
    ndk = os.environ.get("NDK_HOME") or str(newest(sdk() / "ndk"))
    named_tools = {"ANDROID_HOME": str(sdk()), "ANDROID_NDK_HOME": ndk, "NDK_HOME": ndk}
    services = os.environ.get("SELKAR_GOOGLE_SERVICES") or str(KEYS / "selkar-google-services.json")
    if os.environ.get("SELKAR_NO_PUSHES") == "1":
        _log.warning("these packages get no pushes, as asked")
        services = ""
    elif not Path(services).is_file():
        raise SystemExit(f"{services} is missing: the packages would get no pushes (docs/development.md)")
    return release_env.release_env({**os.environ, **named_tools, "SELKAR_GOOGLE_SERVICES": services})


def build_library(abi: str, env: dict[str, str], target: str) -> None:
    """The program for `abi`, kept in STAGE: dx's next build writes the project again."""
    command = ["dx", "build", "--platform", "android", "--release", "--target", TRIPLES[abi]]
    _log.info("+ %s", " ".join(command))
    subprocess.run(command, cwd=APP, check=True, env={**env, "SELKAR_RELEASE_TARGET": target})
    built = MAIN / "jniLibs" / abi / "libmain.so"
    if not built.exists():
        raise SystemExit(f"{built} is missing: dx changed where it puts the library")
    (STAGE / abi).mkdir(parents=True)
    shutil.copy2(built, STAGE / abi / "libmain.so")
    release_env.scrub(STAGE / abi / "libmain.so")


def gradle(*arguments: str, env: dict[str, str], check: bool = True) -> None:
    """Gradle in the project, by its own wrapper."""
    wrapper = PROJECT / ("gradlew.bat" if os.name == "nt" else "gradlew")
    if wrapper.exists():
        subprocess.run([str(wrapper), *arguments, "--quiet"], cwd=PROJECT, check=check, env=env)


def fill_project(kind: str, abis: list[str]) -> Path:
    """Put the libraries of `abis` and the version of `kind` in the project; answers where Gradle leaves its files."""
    shutil.rmtree(MAIN / "jniLibs", ignore_errors=True)
    for abi in abis:
        shutil.copytree(STAGE / abi, MAIN / "jniLibs" / abi)
    script = PROJECT / "app" / "build.gradle.kts"
    text = re.sub(r"versionCode = \d+", f"versionCode = {version_code(version(), kind)}", script.read_text("utf-8"))
    script.write_text(re.sub(r'versionName = "[^"]*"', f'versionName = "{version()}"', text), encoding="utf-8")
    outputs = PROJECT / "app" / "build" / "outputs"
    shutil.rmtree(outputs, ignore_errors=True)
    return outputs


def only(found: list[Path]) -> Path:
    """The one file Gradle made. It is checked before it is signed: a leaked path never gets a signature."""
    if len(found) != 1:
        raise SystemExit(f"Gradle made {[path.name for path in found]}, not one package")
    release_env.check(found[0])
    return found[0]


def package(kind: str, abis: list[str], *, env: dict[str, str], with_key: Key) -> Path:
    """The signed package of `kind`, holding `abis`."""
    outputs = fill_project(kind, abis)
    gradle("assembleRelease", env=env)
    unsigned = only(list(outputs.glob("apk/release/*.apk")))
    out = named(f"-android-{kind}.apk")
    sign(unsigned, out, with_key)
    _log.info("%s", out)
    return out


def bundle(abis: list[str], *, env: dict[str, str], with_key: Key) -> None:
    """The signed bundle for Google Play, without the updater's permission."""
    manifest = MAIN / "AndroidManifest.xml"
    kept, dropped = re.subn(rf"\s*<uses-permission[^>]*{INSTALLING}[^>]*/>", "", manifest.read_text("utf-8"))
    if dropped != 1:
        raise SystemExit(f"{manifest} asks {dropped} times for {INSTALLING}, not once")
    manifest.write_text(kept, encoding="utf-8")
    outputs = fill_project("universal", abis)
    gradle("bundleRelease", env=env)
    # no release holds it, so `named` doesn't know it
    DIST.mkdir(exist_ok=True)
    out = DIST / f"selkar-{version()}-android-play.aab"
    sign_bundle(only(list(outputs.glob("bundle/release/*.aab"))), out, with_key)
    _log.info("%s", out)


def main() -> None:
    """Build the packages asked for."""
    is_for_play = "--play" in sys.argv[1:]
    asked = [word for word in sys.argv[1:] if word != "--play"]
    if unknown := [abi for abi in asked if abi not in TRIPLES]:
        raise SystemExit(f"{unknown} is none of {list(TRIPLES)}")
    abis = asked or list(TRIPLES)
    with_key, env = key(), build_env()
    # dx adds each build's hashed files beside the last's, so an old stylesheet would ship too
    for old in (STAGE, MAIN / "assets"):
        shutil.rmtree(old, ignore_errors=True)
    try:
        for abi in abis:
            build_library(abi, env, "android-play" if is_for_play else f"android-{abi}")
        install_look(PROJECT)
        raise_sdk(PROJECT)
        if is_for_play:
            bundle(abis, env=env, with_key=with_key)
            return
        kinds = {abi: [abi] for abi in abis} | ({} if asked else {"universal": abis})
        for kind, held in kinds.items():
            write_checksum(package(kind, held, env=env, with_key=with_key))
    finally:
        gradle("--stop", env=env, check=False)
        shutil.rmtree(STAGE, ignore_errors=True)


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(levelname)s %(name)s: %(message)s")
    main()
