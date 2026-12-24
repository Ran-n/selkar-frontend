/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:48:25.432297
+ Revised: 	2026/12/24 23:39:44.980464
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
    /// Creates (or opens) the plain mutex and the one named after this program's folder. A folder
    /// that can't be told is logged; the plain mark still holds.
    ///
    /// # Errors
    /// When the plain running mark cannot be created on Windows; other systems never fail here.
    pub fn hold() -> std::io::Result<RunningMark> {
        let mut names = vec![RUNNING_MUTEX.to_owned()];
        match std::env::current_exe() {
            Ok(program) => names.extend(program.parent().map(folder_mutex_name)),
            Err(error) => {
                tracing::warn!(target: "selkar::desktop", %error, "the program's folder is unknown; only the plain running mark is held");
            }
        }
        #[cfg(windows)]
        {
            let mut handles = vec![create_mutex(RUNNING_MUTEX)?];
            for name in &names[1..] {
                handles.extend(folder_mark(name, create_mutex));
                handles.extend(folder_mark(&format!(r"Global\{name}"), create_shared_mutex));
            }
            Ok(RunningMark { _handles: handles })
        }
        #[cfg(not(windows))]
        {
            drop(names);
            Ok(RunningMark {})
        }
    }
}

/// The folder's mark, which this version's uninstaller checks. Without it (a name past the
/// system's length limit) the plain mark still says "running" to older ones: logged, not fatal.
#[cfg(windows)]
fn folder_mark(name: &str, create: fn(&str) -> std::io::Result<isize>) -> Option<isize> {
    create(name)
        .inspect_err(
            |error| tracing::warn!(target: "selkar::desktop", %error, "the folder's running mark couldn't be made"),
        )
        .ok()
}

#[cfg(windows)]
fn create_mutex(name: &str) -> std::io::Result<isize> {
    let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    #[expect(unsafe_code, reason = "one reviewed Win32 call; see SAFETY")]
    // SAFETY: a null-terminated name and no security attributes; nothing of ours is kept.
    let handle = unsafe { windows_sys::Win32::System::Threading::CreateMutexW(std::ptr::null(), 0, wide.as_ptr()) };
    if handle.is_null() {
        return Err(std::io::Error::last_os_error());
    }
    Ok(handle as isize)
}

/// Who may see a mutex of the whole computer: everybody may look (`SYNCHRONIZE`), administrators and the system anything.
#[cfg(windows)]
const EVERYBODY_LOOKS: &str = "D:(A;;0x100000;;;WD)(A;;GA;;;BA)(A;;GA;;;SY)";

/// A mutex that other people's sessions see too. Asking only to look, so a copy that another account opened first is
/// no obstacle.
#[cfg(windows)]
#[expect(unsafe_code, reason = "three reviewed Win32 calls; see the SAFETY comments")]
fn create_shared_mutex(name: &str) -> std::io::Result<isize> {
    use std::ptr::{from_ref, null_mut};
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
    };
    use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
    use windows_sys::Win32::System::Threading::CreateMutexExW;
    const SYNCHRONIZE: u32 = 0x0010_0000;
    let [name, rights] = [name, EVERYBODY_LOOKS].map(|text| crate::shell::wide(text.as_ref()));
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
