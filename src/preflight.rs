//! Pre-install checks: Windows version, architecture, administrator rights, free space on the system drive.
//! The rules are pure and tested here; `probe()` is the only part that talks to Windows.
//! A test target, `std` only (plus `winforge-common` and `windows-sys`).

use std::sync::OnceLock;

/// Windows 10 1809 is the oldest Windows the components support (build 17763).
pub(crate) const MIN_BUILD: u32 = 17763;
/// Free space the system drive needs before installing, in MB (payloads plus unpacked exes).
pub(crate) const NEED_MB: u64 = 150;

/// What the machine offers, read once at start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Info {
    pub(crate) os_major: u32,
    pub(crate) os_build: u32,
    pub(crate) arch_ok: bool,
    pub(crate) free_mb: u64,
    pub(crate) admin: bool,
}

/// Windows 10 build 17763 (1809) or newer; any later major version.
pub(crate) fn version_ok(major: u32, build: u32) -> bool {
    major > 10 || (major == 10 && build >= MIN_BUILD)
}

pub(crate) fn space_ok(free_mb: u64) -> bool {
    free_mb >= NEED_MB
}

pub(crate) fn to_mb(bytes: u64) -> u64 {
    bytes / (1024 * 1024)
}

/// `C:` as a root path `C:\` (the drive letter is kept, doubled separators are not).
fn root(drive: &str) -> String {
    format!("{}\\", drive.trim().trim_end_matches(['\\', '/']))
}

impl Info {
    pub(crate) fn os_ok(&self) -> bool {
        version_ok(self.os_major, self.os_build)
    }

    /// Version and architecture fit; free space and rights are warnings the caller shows on the button.
    #[allow(dead_code)] // the management UI asks this before an install; the window shows `blocker()` for now
    pub(crate) fn supported(&self) -> bool {
        self.os_ok() && self.arch_ok
    }

    /// What blocks installing: 0 nothing, 1 Windows too old, 2 architecture, 3 disk space, 4 not an administrator.
    pub(crate) fn blocker(&self) -> u8 {
        if !self.os_ok() {
            1
        } else if !self.arch_ok {
            2
        } else if !space_ok(self.free_mb) {
            3
        } else if !self.admin {
            4
        } else {
            0
        }
    }
}

#[repr(C)]
struct OsVersionInfoW {
    size: u32,
    major: u32,
    minor: u32,
    build: u32,
    platform: u32,
    csd: [u16; 128],
}

#[link(name = "ntdll")]
unsafe extern "system" {
    fn RtlGetVersion(info: *mut OsVersionInfoW) -> i32;
}

fn free_mb(drive: &str) -> Option<u64> {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let wide: Vec<u16> = root(drive).encode_utf16().chain(std::iter::once(0)).collect();
    let (mut avail, mut total, mut free) = (0u64, 0u64, 0u64);
    let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut avail, &mut total, &mut free) };
    (ok != 0).then(|| to_mb(avail))
}

/// Reads the machine: real Windows calls. Only this function and what it calls touch the system.
pub(crate) fn probe() -> Info {
    let (mut major, mut build) = (0u32, 0u32);
    unsafe {
        let mut v: OsVersionInfoW = std::mem::zeroed();
        v.size = size_of::<OsVersionInfoW>() as u32;
        if RtlGetVersion(&mut v) == 0 {
            major = v.major;
            build = v.build;
        }
    }
    let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
    Info {
        os_major: major,
        os_build: build,
        arch_ok: cfg!(target_pointer_width = "64"),
        free_mb: free_mb(&drive).unwrap_or(0),
        admin: winforge_common::proc::elevated(),
    }
}

/// The same, read once for the whole run.
#[cfg_attr(test, allow(dead_code))] // the test target calls `probe()` directly
pub(crate) fn cached() -> Info {
    static I: OnceLock<Info> = OnceLock::new();
    *I.get_or_init(probe)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(major: u32, build: u32, arch_ok: bool, free_mb: u64, admin: bool) -> Info {
        Info { os_major: major, os_build: build, arch_ok, free_mb, admin }
    }

    #[test]
    fn windows_version_rule() {
        assert!(version_ok(10, 17763));
        assert!(version_ok(10, 19045));
        assert!(version_ok(10, 26100));
        assert!(version_ok(11, 1));
        assert!(!version_ok(10, 17762));
        assert!(!version_ok(10, 10240));
        assert!(!version_ok(6, 7601));
        assert!(!version_ok(0, 0));
    }

    #[test]
    fn space_rule_and_conversion() {
        assert!(space_ok(NEED_MB));
        assert!(!space_ok(NEED_MB - 1));
        assert_eq!(to_mb(150 * 1024 * 1024), 150);
        assert_eq!(to_mb(1024 * 1024 - 1), 0);
    }

    #[test]
    fn drive_root_is_well_formed() {
        assert_eq!(root("C:"), r"C:\");
        assert_eq!(root("D:\\"), r"D:\");
        assert_eq!(root(" e: "), r"e:\");
    }

    #[test]
    fn blocker_codes_in_order() {
        assert_eq!(info(10, 26100, true, 5000, true).blocker(), 0);
        assert_eq!(info(6, 7601, true, 5000, true).blocker(), 1);
        assert_eq!(info(10, 26100, false, 5000, true).blocker(), 2);
        assert_eq!(info(10, 26100, true, 10, true).blocker(), 3);
        assert_eq!(info(10, 26100, true, 5000, false).blocker(), 4);
        assert!(info(10, 26100, true, 10, false).supported());
        assert!(!info(6, 7601, true, 5000, true).supported());
        assert!(!info(10, 26100, false, 5000, true).supported());
    }

    #[test]
    fn probe_reads_this_machine() {
        let i = probe();
        assert!(i.os_major >= 10, "major {}", i.os_major);
        assert!(i.os_build > 0);
        assert!(i.free_mb > 0);
    }
}
