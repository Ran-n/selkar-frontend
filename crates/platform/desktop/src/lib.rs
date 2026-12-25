/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:21:59.074205
+ Revised: 	2026/12/25 00:19:32.762927
*/

//! What the updater needs from the desktop: replacing the running program, starting a program that outlives this one or runs as an administrator,
//! the installed-app record, the installer's running mark, opening a file, and a message before the app has a window. Knows nothing of releases or signatures.

mod elevate;
mod fresh;
mod launch;
mod leftovers;
mod offer_page;
mod open;
mod plain;
mod probe;
mod process;
mod record;
mod replace;
mod running_mark;
mod scheme;
mod session;
#[cfg(windows)]
mod shell;
mod swap;

pub use elevate::{ERROR_CANCELLED, run_elevated};
pub use fresh::{copy_fresh, create_fresh};
pub use launch::{launch_detached, launch_detached_pid, launch_detached_with_temp};
pub use leftovers::remove_leftovers;
pub use offer_page::offer_page;
pub use open::open;
pub use plain::read_plain;
pub use probe::probe_beside;
pub use process::process_running_since;
pub use record::{RecordFields, UninstallEntry};
pub use replace::{replace_program, schedule_removal};
pub use running_mark::{RUNNING_MUTEX, RunningMark, folder_mutex_name};
pub use scheme::system_is_dark;
pub use session::is_session_user;
pub use swap::{ASIDE, STAGED, StdOps, SwapOps, sibling, swap_in};
