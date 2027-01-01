//! Starting an installed program's own uninstaller and watching it finish.

use super::apps::{read_programs, split_uninstall_cmd};
use crate::sys::wide;
use std::ptr::null;
use windows_sys::Win32::{
    Foundation::{CloseHandle, ERROR_ELEVATION_REQUIRED, GetLastError, HANDLE},
    System::Threading::{CreateProcessW, INFINITE, PROCESS_INFORMATION, STARTUPINFOW, WaitForSingleObject},
    UI::{
        Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW},
        WindowsAndMessaging::SW_SHOWNORMAL,
    },
};

/// The running uninstaller; closes its handle when dropped and can be waited on.
pub struct Uninstall(isize);

impl Uninstall {
    pub fn wait(&self) {
        if self.0 != 0 {
            unsafe { WaitForSingleObject(self.0 as HANDLE, INFINITE) };
        }
    }
}

impl Drop for Uninstall {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe { CloseHandle(self.0 as HANDLE) };
        }
    }
}

/// Waits for a started uninstaller in a thread, then has the programs list read again, twice: some uninstallers end
/// before they have removed their registry entry.
pub fn watch_uninstall(u: Uninstall, ping: fn()) {
    std::thread::spawn(move || {
        u.wait();
        std::thread::sleep(std::time::Duration::from_millis(900));
        read_programs(ping);
        std::thread::sleep(std::time::Duration::from_millis(3000));
        read_programs(ping);
    });
}

/// Starts a program's own uninstaller (the command line it registered, see `removal_cmd` for Windows Installer's).
/// `None` when it could not be started (for example the user said no to the UAC prompt).
pub fn uninstall(cmd: &str) -> Option<Uninstall> {
    unsafe {
        let mut si: STARTUPINFOW = std::mem::zeroed();
        si.cb = size_of::<STARTUPINFOW>() as u32;
        let mut pi: PROCESS_INFORMATION = std::mem::zeroed();
        let mut line = wide(cmd);
        if CreateProcessW(null(), line.as_mut_ptr(), null(), null(), 0, 0, null(), null(), &si, &mut pi) == 0 {
            if GetLastError() == ERROR_ELEVATION_REQUIRED {
                let (exe, args) = split_uninstall_cmd(cmd);
                if !exe.is_empty() {
                    let verb = wide("runas");
                    let file = wide(&exe);
                    let params = wide(&args);
                    let mut sei: SHELLEXECUTEINFOW = std::mem::zeroed();
                    sei.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
                    sei.fMask = SEE_MASK_FLAG_NO_UI | SEE_MASK_NOCLOSEPROCESS;
                    sei.lpVerb = verb.as_ptr();
                    sei.lpFile = file.as_ptr();
                    sei.lpParameters = if args.is_empty() { null() } else { params.as_ptr() };
                    sei.nShow = SW_SHOWNORMAL;
                    if ShellExecuteExW(&mut sei) != 0 && !sei.hProcess.is_null() {
                        return Some(Uninstall(sei.hProcess as isize));
                    }
                }
            }
            return None;
        }
        let _ = CloseHandle(pi.hThread);
        Some(Uninstall(pi.hProcess as isize))
    }
}
