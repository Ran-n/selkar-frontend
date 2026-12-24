/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 08:19:51.509366
+ Revised: 	2026/12/24 20:52:54.786207
*/

//! Running this program again as an administrator, for a folder only an administrator may write.
//! The Windows prompt is the user's; a declined prompt is reported with [`ERROR_CANCELLED`].

use std::io;
use std::path::Path;

#[cfg(windows)]
mod quote;
#[cfg(windows)]
mod windows;

/// The Windows error a declined elevation prompt gives (`ERROR_CANCELLED`).
pub const ERROR_CANCELLED: i32 = 1223;

/// Runs `program` with `arguments` as an administrator, waits for it, and returns its exit code.
///
/// # Errors
/// [`ERROR_CANCELLED`] when the person says no to the prompt, else why it couldn't run.
#[cfg(windows)]
pub fn run_elevated(program: &Path, arguments: &[String]) -> io::Result<u32> {
    windows::run(program, &quote::join_arguments(arguments))
}

/// Runs `program` as an administrator: only Windows' installed copies need it.
///
/// # Errors
/// Always, with `Unsupported`, on this system.
#[cfg(not(windows))]
pub fn run_elevated(_program: &Path, _arguments: &[String]) -> io::Result<u32> {
    Err(io::Error::from(io::ErrorKind::Unsupported))
}
