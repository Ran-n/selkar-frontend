/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:48:25.432297
+ Revised: 	2026/12/25 00:19:32.817563
*/

//! Named mutexes that mark the app as running, for the installer: Uninstall checks for the one
//! named after its install folder (`CheckForMutexes` in `packaging/windows/selkar.iss`) and
//! asks the user to quit first; Setup closes a running copy itself (`CloseApplications=force`).
//! Named per folder, a copy elsewhere (a portable one, or the installer test's beside a real
//! install) never holds up another folder's uninstall. The plain name is held too, for a check
//! that doesn't know the folder. A copy for everyone on the computer may be open in another person's session, where those
//! names aren't seen, so the folder's is also held for the whole computer (`Global\`). It isn't a single-instance lock: it only says "running".

use std::path::Path;

/// The plain mutex's name, held by every running copy wherever it is.
pub const RUNNING_MUTEX: &str = "selkar-running";

/// The mutex a copy in `folder` holds; `packaging/windows/selkar.iss` builds the same name
/// from `{app}`: the folder's path, ASCII-lowercased (Inno Setup's `Lowercase` changes only A-Z),
/// with `/` for `\` (a mutex name can't hold a backslash) and `;` for `,` (the installer's
/// mutex check takes a comma-separated list), after `selkar-running:`.
#[must_use]
pub fn folder_mutex_name(folder: &Path) -> String {
    let path = folder
        .to_string_lossy()
        .to_ascii_lowercase()
        .replace('\\', "/")
        .replace(',', ";");
    format!("{RUNNING_MUTEX}:{}", path.trim_end_matches('/'))
}

/// Held until the process ends: the system closes the handles then, which is what the installer
/// relies on (Inno Setup's docs advise against closing them earlier).
pub struct RunningMark {
    #[cfg(windows)]
    _handles: Vec<isize>,
}

impl RunningMark {
    /// Creates (or opens) the plain mutex and those named after this program's folder. Each stands alone: one that can't
    /// be held is logged, and the app runs on.
    #[must_use]
    pub fn hold() -> RunningMark {
        #[cfg(windows)]
        {
            RunningMark {
                _handles: names().iter().filter_map(|name| mark(name)).collect(),
            }
        }
        #[cfg(not(windows))]
        {
            RunningMark {}
        }
    }
}

/// Every name this copy holds.
#[cfg(windows)]
fn names() -> Vec<String> {
    let mut names = vec![RUNNING_MUTEX.to_owned()];
    match std::env::current_exe() {
        Ok(program) => {
            let folder = program.parent().map(folder_mutex_name);
            names.extend(folder.into_iter().flat_map(|name| [format!(r"Global\{name}"), name]));
        }
        Err(error) => {
            tracing::warn!(target: "selkar::desktop", %error, "the program's folder is unknown; only the plain running mark is held");
        }
    }
    names
}

/// One mark. It can fail for a name past the system's length limit, or one that another account holds and closed to
/// everybody: the installer may then not see this copy, which is logged.
#[cfg(windows)]
fn mark(name: &str) -> Option<isize> {
    create_shared_mutex(name)
        .inspect_err(|error| tracing::warn!(target: "selkar::desktop", %error, "a running mark couldn't be held"))
        .ok()
}

/// Who may see a mark: everybody may look (`SYNCHRONIZE`), administrators and the system anything.
#[cfg(windows)]
const EVERYBODY_LOOKS: &str = "D:(A;;0x100000;;;WD)(A;;GA;;;BA)(A;;GA;;;SY)";

/// Creates a mark, or opens the one another copy holds. Asking only to look, so a copy that another account, or an
/// administrator, opened first is no obstacle.
#[cfg(windows)]
fn create_shared_mutex(name: &str) -> std::io::Result<isize> {
    create_mutex_for(name, EVERYBODY_LOOKS)
}

#[cfg(windows)]
#[expect(unsafe_code, reason = "three reviewed Win32 calls; see the SAFETY comments")]
fn create_mutex_for(name: &str, rights: &str) -> std::io::Result<isize> {
    use std::ptr::{from_ref, null_mut};
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
    };
    use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
    use windows_sys::Win32::System::Threading::CreateMutexExW;
    const SYNCHRONIZE: u32 = 0x0010_0000;
    let [name, rights] = [name, rights].map(|text| crate::shell::wide(text.as_ref()));
    let mut descriptor = null_mut();
    // SAFETY: a null-terminated text, and an output pointer of ours that receives a block to free below.
    let read = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            rights.as_ptr(),
            SDDL_REVISION_1,
            &raw mut descriptor,
            null_mut(),
        )
    };
    if read == 0 {
        return Err(std::io::Error::last_os_error());
    }
    let attributes = SECURITY_ATTRIBUTES {
        nLength: u32::try_from(size_of::<SECURITY_ATTRIBUTES>()).unwrap_or(0),
        lpSecurityDescriptor: descriptor,
        bInheritHandle: 0,
    };
    // SAFETY: the attributes, their descriptor and the null-terminated name outlive the call.
    let handle = unsafe { CreateMutexExW(from_ref(&attributes), name.as_ptr(), 0, SYNCHRONIZE) };
    let error = std::io::Error::last_os_error();
    // SAFETY: the block came from the first call and isn't used after this.
    unsafe { LocalFree(descriptor) };
    if handle.is_null() {
        Err(error)
    } else {
        Ok(handle as isize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn a_mark_of_the_whole_computer_can_be_held_twice() {
        let name = format!(r"Global\selkar-test-{}", std::process::id());
        create_shared_mutex(&name).expect("the first copy");
        create_shared_mutex(&name).expect("a second one, which may only look");
    }

    /// Another account can hold the name and let nobody near it: the app starts all the same.
    #[cfg(windows)]
    #[test]
    fn a_mark_nobody_may_open_is_done_without() {
        let name = format!(r"Global\selkar-test-closed-{}", std::process::id());
        create_mutex_for(&name, "D:").expect("the mark closed to everybody");
        assert!(mark(&name).is_none(), "closed to this copy too");
    }

    #[cfg(windows)]
    #[test]
    fn a_copy_is_marked_for_its_session_and_for_the_whole_computer() {
        let names = names();
        assert_eq!(names[0], RUNNING_MUTEX);
        assert_eq!(names[1], format!(r"Global\{}", names[2]));
    }

    #[test]
    fn a_folder_names_its_mutex_as_the_installer_does() {
        assert_eq!(
            folder_mutex_name(Path::new(r"C:\Users\Ada\AppData\Local\Programs\selkar")),
            "selkar-running:c:/users/ada/appdata/local/programs/selkar"
        );
        assert_eq!(
            folder_mutex_name(Path::new(r"D:\Ünïcode\")),
            "selkar-running:d:/Ünïcode"
        );
        assert_eq!(
            folder_mutex_name(Path::new(r"E:\Smith, Ada\apps")),
            "selkar-running:e:/smith; ada/apps"
        );
    }
}
