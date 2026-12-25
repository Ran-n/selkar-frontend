/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 23:39:48.291257
+ Revised: 	2026/12/25 00:19:32.844622
*/

//! Whether this process runs as the person whose desktop it is on. An administrator's run may not: Windows asks for an
//! administrator's password where the person isn't one, and the run is then that administrator's.

/// Whether the process's account is the one signed in to this session. `false` when Windows can't say, which is logged: an
/// app that stays closed is a smaller harm than one opened as an administrator.
#[must_use]
pub fn is_session_user() -> bool {
    imp::is_session_user()
}

#[cfg(windows)]
mod imp {
    use std::io;

    use windows_sys::Win32::System::RemoteDesktop::{
        WTS_CURRENT_SESSION, WTS_INFO_CLASS, WTSDomainName, WTSFreeMemory, WTSQuerySessionInformationW, WTSUserName,
    };

    pub fn is_session_user() -> bool {
        let session = asked(WTSUserName).and_then(|user| Ok((user, asked(WTSDomainName)?)));
        let (user, domain) = match session {
            Ok(session) => session,
            Err(error) => {
                tracing::warn!(target: "selkar::update", %error, "whose session this is couldn't be told");
                return false;
            }
        };
        // Windows sets both for every process, from its account
        let same = |name: &str, value: &str| std::env::var(name).is_ok_and(|mine| mine.eq_ignore_ascii_case(value));
        same("USERNAME", &user) && same("USERDOMAIN", &domain)
    }

    /// A text Windows keeps of this session.
    #[expect(unsafe_code, reason = "two reviewed Win32 calls; see the SAFETY comments")]
    fn asked(what: WTS_INFO_CLASS) -> io::Result<String> {
        let (mut text, mut bytes) = (std::ptr::null_mut::<u16>(), 0_u32);
        // SAFETY: a null server is this computer, and both outputs are ours; the text is freed below.
        let told = unsafe {
            WTSQuerySessionInformationW(
                std::ptr::null_mut(),
                WTS_CURRENT_SESSION,
                what,
                &raw mut text,
                &raw mut bytes,
            )
        };
        if told == 0 || text.is_null() {
            return Err(io::Error::last_os_error());
        }
        let length = usize::try_from(bytes).unwrap_or(0) / size_of::<u16>();
        // SAFETY: Windows says the block holds this many bytes, and it stays until the free on the next line.
        let said = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(text, length) });
        // SAFETY: the block came from the call above and isn't used after this.
        unsafe { WTSFreeMemory(text.cast()) };
        Ok(said.trim_end_matches('\0').to_owned())
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn is_session_user() -> bool {
        true
    }
}

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn the_tests_run_as_whoever_signed_in() {
        assert!(super::is_session_user());
    }
}
