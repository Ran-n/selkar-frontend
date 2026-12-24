#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 17:48:29.206472
Revised: 2026/12/24 17:23:39.716812

Publish a release on GitHub and GitLab from the files on this computer, each with its `.b3` and `.minisig` beside it.

GitHub's draft, which the release workflow made, gets the files it lacks and goes public once GitLab holds them all
too, because the app asks both for the latest version and must find every file there. Files already up are left alone,
so it can be run again after a failure. Both must list every file at its size, or it stops.

Usage: python packaging/publish.py --repo selkar-frontend --tag v1.2.3 --title "Selkar 1.2.3" --notes notes.md FILE...
Needs `gh` and `glab` signed in.
"""

import argparse
import json
import logging
import subprocess
from pathlib import Path

OWNER = "Ran-n"
_log = logging.getLogger("packaging.publish")


def run(*command: str, check: bool = True) -> str:
    """What a command prints."""
    done = subprocess.run(command, capture_output=True, text=True, check=False, encoding="utf-8")
    if check and done.returncode:
        raise SystemExit(f"{' '.join(command[:4])} failed: {done.stderr.strip() or done.stdout.strip()}")
    return done.stdout if done.returncode == 0 else ""


class GitHub:
    """GitHub, through `gh`."""

    def __init__(self, args: argparse.Namespace) -> None:
        """Say which release."""
        self.repo, self.args = f"{OWNER}/{args.repo}", args

    def listed(self) -> dict[str, int]:
        """The release's files and their sizes."""
        told = run("gh", "release", "view", self.args.tag, "-R", self.repo, "--json", "assets")
        return {asset["name"]: asset["size"] for asset in json.loads(told)["assets"]}

    def make(self) -> None:
        """Make the draft when the workflow made none, and give it its title and notes."""
        about = ["--title", self.args.title, "--notes-file", str(self.args.notes), "-R", self.repo]
        if not run("gh", "release", "view", self.args.tag, "-R", self.repo, check=False):
            run("gh", "release", "create", self.args.tag, "--draft", "--verify-tag", *about)
        run("gh", "release", "edit", self.args.tag, *about)

    def upload(self, file: Path) -> None:
        """Add a file."""
        run("gh", "release", "upload", self.args.tag, str(file), "-R", self.repo)

    def open(self) -> None:
        """Show the draft to everybody."""
        run("gh", "release", "edit", self.args.tag, "--draft=false", "--latest", "-R", self.repo)


class GitLab:
    """GitLab, through `glab`."""

    def __init__(self, args: argparse.Namespace) -> None:
        """Say which release."""
        self.repo, self.args = f"{OWNER}/{args.repo}", args
        self.path = f"projects/{OWNER}%2F{args.repo}/releases/{args.tag}"

    def listed(self) -> dict[str, int]:
        """The release's files and their sizes, by the uploads behind them: asking each address gets refused."""
        named = {link["name"] for link in json.loads(run("glab", "api", self.path))["assets"]["links"]}
        uploads = json.loads(run("glab", "api", f"projects/{OWNER}%2F{self.args.repo}/uploads?per_page=100"))
        # newest first: this release is among the last 100, and the newest of a name is the one that counts
        return {file["filename"]: file["size"] for file in reversed(uploads) if file["filename"] in named}

    def make(self) -> None:
        """Make the release unless it is there."""
        if not run("glab", "api", self.path, check=False):
            about = ["--name", self.args.title, "--notes-file", str(self.args.notes)]
            run("glab", "release", "create", self.args.tag, "-R", self.repo, *about)

    def upload(self, file: Path) -> None:
        """Add a file, at the address the app expects."""
        run("glab", "release", "upload", self.args.tag, str(file), "-R", self.repo)


def fill(forge: GitHub | GitLab, files: list[Path]) -> None:
    """Make the release, send what it lacks, and check that it lists everything."""
    name = type(forge).__name__
    forge.make()
    there = forge.listed()
    for file in files:
        if file.name not in there:
            _log.info("%s: %s", name, file.name)
            forge.upload(file)
    there = forge.listed()
    if wrong := [file.name for file in files if there.get(file.name) != file.stat().st_size]:
        raise SystemExit(f"{name} doesn't hold {wrong} as they are here")
    _log.info("%s holds all %d files", name, len(files))


def main() -> None:
    """Publish."""
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for name in ("--repo", "--tag", "--title"):
        parser.add_argument(name, required=True)
    parser.add_argument("--notes", type=Path, required=True)
    parser.add_argument("files", type=Path, nargs="+")
    args = parser.parse_args()
    files = [file.with_name(file.name + ending) for file in args.files for ending in ("", ".b3", ".minisig")]
    if missing := [file.name for file in files if not file.is_file()]:
        raise SystemExit(f"missing: {missing}")
    github = GitHub(args)
    fill(github, files)
    fill(GitLab(args), files)
    github.open()
    _log.info("%s is out", args.title)


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(levelname)s %(name)s: %(message)s")
    main()
