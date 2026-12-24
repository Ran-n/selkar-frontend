@echo off
:: -----------------------------------------------------------------------------
::+ Authors: 	Ran# <ran.hash@proton.me>
::+ Created: 	2026/12/23 07:49:55.319410
::+ Revised: 	2026/12/24 12:22:17.645768
:: -----------------------------------------------------------------------------

rem Links x86_64-linux-android for dx on Windows: see ndk_link.py.
python "%~dp0ndk_link.py" x86_64-linux-android28 %*
