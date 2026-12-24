#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 18:46:22.020298
Revised: 2026/12/24 17:23:41.400086

A release served on this computer as GitHub and GitLab serve one, for the update tests, signed with throwaway keys.
"""

import functools
import http.server
import json
import os
import subprocess
import sys
import threading
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.append(str(ROOT / "packaging"))
from release_files import write_checksum

NEWER = "9.9.9"


def sign_tool(*arguments: str) -> str:
    """`selkar-sign`, built as the newer version so that it takes its files."""
    command = ["cargo", "run", "--quiet", "--package", "selkar-sign", "--", *arguments]
    env = os.environ | {"SELKAR_TEST_VERSION": NEWER}
    return subprocess.run(command, cwd=ROOT, check=True, env=env, capture_output=True, text=True).stdout


def new_key(secret: Path) -> str:
    """A key for this run, kept in `secret`; gives its public half."""
    secret.unlink(missing_ok=True)
    return sign_tool("keygen", str(secret)).splitlines()[1]


class Quiet(http.server.SimpleHTTPRequestHandler):
    """Serves the release without a line per request."""

    def log_message(self, *_args: object) -> None:
        """Say nothing."""


class Forge:
    """The newer version's release: the files in one folder, all of its."""

    def __init__(self, files: list[Path], port: int = 0) -> None:
        """Give each file its checksum, and serve them."""
        self.files, self.folder = files, files[0].parent
        for file in files:
            write_checksum(file)
        handler = functools.partial(Quiet, directory=str(self.folder))
        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", port), handler)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.address = f"http://127.0.0.1:{self.server.server_port}"
        self.sources = f"{self.address}/github|{self.address}/gitlab"
        self.describe()

    def describe(self) -> None:
        """What the two forges answer."""
        names = [file.name + ending for file in self.files for ending in ("", ".b3", ".minisig")]
        links = [{"name": name, "browser_download_url": f"{self.address}/{name}"} for name in names]
        github = {"tag_name": f"v{NEWER}", "html_url": f"{self.address}/page", "assets": links}
        (self.folder / "github").write_text(json.dumps(github), encoding="utf-8")
        assets = {"links": [{"name": name, "url": f"{self.address}/{name}"} for name in names]}
        gitlab = {"tag_name": f"v{NEWER}", "_links": {"self": f"{self.address}/page"}, "assets": assets}
        (self.folder / "gitlab").write_text(json.dumps(gitlab), encoding="utf-8")

    def sign(self, secret: Path) -> None:
        """Sign every file with one of this run's keys."""
        for file in self.files:
            file.with_name(file.name + ".minisig").unlink(missing_ok=True)
        sign_tool("sign", str(secret), *map(str, self.files))
