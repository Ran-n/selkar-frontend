#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 07:49:54.398434
Revised: 2026/12/24 12:22:18.607128

Link an Android build with the NDK's clang, working around dx 0.7.10 on Windows.

dx hands the linker its arguments as `@file`, one argument per line, with Windows paths. clang reads such a
file with GNU quoting, where a backslash escapes the next character, so every path arrives without its
separators and the link fails ("no such file or directory: 'C:Usersyou...'"). This rewrites the file with
forward slashes and quotes each argument, then runs clang for the target and API level dx itself would use.

Usage (from the per-target .cmd wrappers that .cargo/config.toml names): ndk_link.py <clang-target> @<args-file>
Needs NDK_HOME.
"""

import os
import subprocess
import sys
from pathlib import Path


def ndk_clang() -> Path:
    ndk = os.environ.get("NDK_HOME") or os.environ.get("ANDROID_NDK_HOME")
    if not ndk:
        raise SystemExit("set NDK_HOME to an Android NDK")
    root = Path(ndk)
    return root / "toolchains" / "llvm" / "prebuilt" / "windows-x86_64" / "bin" / "clang.exe"


def rewritten(args_file: Path) -> Path:
    lines = [line for line in args_file.read_text(encoding="utf-8").splitlines() if line]
    quoted = ['"' + line.replace("\\", "/").replace('"', '\\"') + '"' for line in lines]
    out = args_file.with_suffix(args_file.suffix + ".fixed")
    out.write_text("\n".join(quoted), encoding="utf-8")
    return out


def main() -> int:
    target, *rest = sys.argv[1:]
    fixed: list[Path] = []  # the rewritten args files, removed once the link is over
    try:
        args = []
        for arg in rest:
            if arg.startswith("@"):
                fixed.append(rewritten(Path(arg[1:])))
                args.append(f"@{fixed[-1]}")
            else:
                args.append(arg.replace("\\", "/"))
        return subprocess.run([str(ndk_clang()), f"--target={target}", *args], check=False).returncode
    finally:
        for path in fixed:
            path.unlink(missing_ok=True)


if __name__ == "__main__":
    sys.exit(main())
