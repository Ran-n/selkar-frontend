@echo off
:: -----------------------------------------------------------------------------
::+ Authors: 	Ran# <ran.hash@proton.me>
::+ Created: 	2026/12/23 07:49:54.831129
::+ Revised: 	2026/12/24 12:22:16.926379
:: -----------------------------------------------------------------------------

rem Links aarch64-linux-android for dx on Windows: see ndk_link.py.
python "%~dp0ndk_link.py" aarch64-linux-android28 %*
