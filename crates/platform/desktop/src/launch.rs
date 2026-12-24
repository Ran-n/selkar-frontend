/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.943418
+ Revised: 	2026/12/24 23:39:44.779674
*/

use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

/// Starts `program` on its own: no inherited input or output, and on Windows outside this
/// console and process group, so closing this copy doesn't close it. The error never names the
/// path: it is logged, and the path holds the user's name.
///
/// # Errors
/// When `program` is not a file or the system refuses to start it.
pub fn launch_detached(program: &Path, arguments: &[String]) -> io::Result<()> {
    launch_detached_pid(program, arguments).map(drop)
}

/// Like [`launch_detached`], and returns the new process id, so a note can name the process.
///
/// # Errors
/// When `program` is not a file or the system refuses to start it.
pub fn launch_detached_pid(program: &Path, arguments: &[String]) -> io::Result<u32> {
    launch(program, arguments, None)
}

/// Like [`launch_detached_pid`], for an administrator's program that must not keep its temporary files where another
/// program can swap them: they go in `temp`, made anew.
///
/// # Errors
/// When `temp` cannot be made anew, `program` is not a file, or the system refuses to start it.
pub fn launch_detached_with_temp(program: &Path, arguments: &[String], temp: &Path) -> io::Result<u32> {
    match std::fs::remove_dir_all(temp) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    std::fs::create_dir(temp)?;
    launch(program, arguments, Some(temp))
}

fn launch(program: &Path, arguments: &[String], temp: Option<&Path>) -> io::Result<u32> {
    if !program.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "the program doesn't exist".to_owned(),
        ));
    }
    let mut command = Command::new(program);
    command
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(temp) = temp {
        command.env("TMP", temp).env("TEMP", temp);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    command.spawn().map(|child| child.id())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn an_administrators_program_gets_a_new_temporary_folder() {
        let folder = tempfile::tempdir().unwrap();
        let (temp, said) = (folder.path().join("temp"), folder.path().join("said"));
        std::fs::create_dir(&temp).unwrap();
        std::fs::write(temp.join("planted"), b"x").unwrap();
        let shell = std::env::var_os("ComSpec").expect("cmd");
        let script = format!("echo %TEMP%>{0}.part&& move {0}.part {0}", said.display());
        launch_detached_with_temp(Path::new(&shell), &["/C".to_owned(), script], &temp).unwrap();
        for _ in 0..100 {
            if said.exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        assert_eq!(
            std::fs::read_to_string(said).unwrap().trim(),
            temp.display().to_string()
        );
        assert!(!temp.join("planted").exists());
    }

    #[test]
    fn a_missing_program_is_reported() {
        let error = launch_detached(Path::new("no/such/program"), &[]).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(!error.to_string().contains("such"), "{error}");
    }
}
