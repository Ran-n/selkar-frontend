#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/25 00:04:50.326567
Revised: 2026/12/25 00:14:26.281919

The test emulator made ready: after a boot no app starts until its PIN is entered, and for some minutes the phone is so
busy that Android calls a starting app stuck.
"""

import time
from collections.abc import Callable

PIN = "1111"
UNLOCK_TRIES = 4  # under the five wrong ones that make the phone wait
CALM = 4.0  # the load of one minute at which apps start in their usual time
SETTLES = 300  # seconds


def unlock(shell: Callable[[str], str]) -> None:
    """Enter the PIN through `shell`, a phone's own, unless it is in already."""
    for _ in range(UNLOCK_TRIES):
        shell("input keyevent KEYCODE_WAKEUP; wm dismiss-keyguard")
        if "RUNNING_UNLOCKED" in shell("dumpsys user"):
            settle(shell)
            return
        time.sleep(3)  # right after a boot the lock screen takes a while to listen
        shell(f"input text {PIN}; input keyevent KEYCODE_ENTER")
        time.sleep(5)
    raise SystemExit("the emulator stays locked")


def settle(shell: Callable[[str], str]) -> None:
    """Wait until the phone has done what a boot leaves it to do."""
    deadline = time.monotonic() + SETTLES
    while (load := float(shell("cat /proc/loadavg").split()[0])) > CALM:
        if time.monotonic() > deadline:
            raise SystemExit(f"the emulator stays busy: its load is {load}")
        time.sleep(5)
