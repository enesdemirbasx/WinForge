//! Shortcut files (.lnk) written through the shell's own link object (IShellLinkW): no PowerShell window, and paths
//! and arguments go in as text, never inside a script string that would need escaping.
use std::path::Path;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
use windows::core::{Interface, PCWSTR};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// Runs `f` with COM initialised for this thread (left initialised again on return unless it was ours).
fn with_com<T>(f: impl FnOnce() -> windows::core::Result<T>) -> windows::core::Result<T> {
    let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let r = f();
    if com.is_ok() {
        unsafe { CoUninitialize() };
    }
    r
}

/// Writes `lnk` pointing at `target` with `args`.
pub(crate) fn shortcut(lnk: &Path, target: &Path, args: &str) -> Result<(), String> {
    let lnk_w = wide(&lnk.display().to_string());
    let target_w = wide(&target.display().to_string());
    let args_w = wide(args);
    with_com(|| unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.SetPath(PCWSTR(target_w.as_ptr()))?;
        link.SetArguments(PCWSTR(args_w.as_ptr()))?;
        link.cast::<IPersistFile>()?.Save(PCWSTR(lnk_w.as_ptr()), true)
    })
    .map_err(|e| format!("{}: {e}", lnk.display()))
}

/// Name of the shortcut on the user's desktop that runs `recover --yes`: the way back to a working shell when ours
/// does not come up (M16).
pub(crate) const RECOVERY_LNK: &str = "WinForge Recovery.lnk";

/// `<desktop>\<name>` when the Desktop folder is known; None when Windows could not tell us where it is.
pub(crate) fn desktop_lnk(desktop: &str, name: &str) -> Option<std::path::PathBuf> {
    (!desktop.is_empty()).then(|| Path::new(desktop).join(name))
}

/// Writes the desktop recovery shortcut pointing at `exe` (the installer/launcher in Program Files).
pub(crate) fn recovery_shortcut(desktop: &str, exe: &Path) -> Result<(), String> {
    let lnk = desktop_lnk(desktop, RECOVERY_LNK).ok_or_else(|| "Desktop folder unknown".to_string())?;
    shortcut(&lnk, exe, "recover --yes")
}

/// The installed exe a shortcut can call: `WinForge.exe`, else `WinForge Updater.exe`.
pub(crate) fn installed_launcher() -> Option<std::path::PathBuf> {
    let dir = Path::new(&winforge_common::launch::program_files_dir()).join("WinForge");
    ["WinForge.exe", "WinForge Updater.exe"].iter().map(|n| dir.join(n)).find(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Com::STGM_READ;

    fn cstr(b: &[u16]) -> String {
        let n = b.iter().position(|&c| c == 0).unwrap_or(b.len());
        String::from_utf16_lossy(&b[..n])
    }

    /// What a .lnk opens, read back through the shell: (target, arguments).
    fn read(lnk: &Path) -> Option<(String, String)> {
        let lnk_w = wide(&lnk.display().to_string());
        with_com(|| unsafe {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            link.cast::<IPersistFile>()?.Load(PCWSTR(lnk_w.as_ptr()), STGM_READ)?;
            let mut b = [0u16; 520];
            link.GetPath(&mut b, std::ptr::null_mut(), 0)?;
            let mut a = [0u16; 1024];
            link.GetArguments(&mut a)?;
            Ok((cstr(&b), cstr(&a)))
        })
        .ok()
    }

    #[test]
    fn writes_a_shortcut_the_shell_reads_back_with_its_target_and_arguments() {
        let dir = std::env::temp_dir().join(format!("winforge-lnk-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let lnk = dir.join("It's a test.lnk");
        let target = dir.join("my app.exe");
        let args = "--recover --yes \"quoted arg\"";
        shortcut(&lnk, &target, args).unwrap();
        let bytes = std::fs::read(&lnk).unwrap();
        assert_eq!(&bytes[..4], &[0x4C, 0, 0, 0], "a shell link starts with the LNK magic");
        let (file, got_args) = read(&lnk).expect("the shell reads the link back");
        assert!(file.eq_ignore_ascii_case(&target.display().to_string()), "{file}");
        assert_eq!(got_args, args);
        assert!(shortcut(&dir.join("no such dir").join("x.lnk"), &target, "").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn recovery_shortcut_runs_recover_yes_from_the_desktop_folder() {
        let desktop = std::env::temp_dir().join(format!("winforge-desktop-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&desktop);
        std::fs::create_dir_all(&desktop).unwrap();
        let exe = desktop.join("WinForge.exe");
        recovery_shortcut(&desktop.display().to_string(), &exe).unwrap();
        let lnk = desktop.join(RECOVERY_LNK);
        assert!(desktop_lnk("", RECOVERY_LNK).is_none());
        assert_eq!(recovery_shortcut("", &exe).unwrap_err(), "Desktop folder unknown");
        let (file, args) = read(&lnk).expect("the shell reads the recovery link back");
        assert!(file.eq_ignore_ascii_case(&exe.display().to_string()), "{file}");
        assert_eq!(args, "recover --yes");
        let _ = std::fs::remove_dir_all(&desktop);
    }
}
