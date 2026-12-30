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
        let dir = std::env::temp_dir().join(format!("winrust-lnk-test-{}", std::process::id()));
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
}
