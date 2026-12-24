@echo off
:: -----------------------------------------------------------------------------
::+ Authors: 	Ran# <ran.hash@proton.me>
::+ Created: 	2026/12/23 07:49:55.051431
::+ Revised: 	2026/12/24 17:23:38.768241
:: -----------------------------------------------------------------------------

rem Links armv7-linux-androideabi for dx on Windows: see ndk_link.py.
python "%~dp0ndk_link.py" armv7a-linux-androideabi28 %*
