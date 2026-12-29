//! Right-to-left layout of a window in a right-to-left language (Arabic).
//!
//! `apply` sets WS_EX_LAYOUTRTL on a top-level window when the UI language is right-to-left and
//! clears it otherwise. Windows then mirrors the window's client area: standard controls (edit,
//! button, list, menus, scroll bars) and GDI drawing are laid out from right to left. Layouts the
//! program paints itself with Direct2D are not mirrored; they keep the order their code gives.

/// The extended window style after setting or clearing WS_EX_LAYOUTRTL (pure, tested).
pub fn ex_style(current: isize, rtl: bool) -> isize {
    const WS_EX_LAYOUTRTL: isize = 0x0040_0000;
    if rtl { current | WS_EX_LAYOUTRTL } else { current & !WS_EX_LAYOUTRTL }
}

/// Mirrors a top-level window when `rtl` is true (or when the current language is right-to-left);
/// call it right after CreateWindowExW and after a language switch. Returns true when the style changed.
pub fn apply_with(hwnd: isize, rtl: bool) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GWL_EXSTYLE, GetWindowLongPtrW, SetWindowLongPtrW};
    if hwnd == 0 {
        return false;
    }
    let old = unsafe { GetWindowLongPtrW(hwnd as _, GWL_EXSTYLE) };
    let new = ex_style(old, rtl);
    if new == old {
        return false;
    }
    unsafe { SetWindowLongPtrW(hwnd as _, GWL_EXSTYLE, new) };
    true
}

/// Mirrors `hwnd` when the current language is right-to-left.
pub fn apply(hwnd: isize) -> bool {
    apply_with(hwnd, crate::lang().is_rtl())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sets_and_clears_layout_rtl() {
        assert_eq!(ex_style(0, true), 0x0040_0000);
        assert_eq!(ex_style(0x8, true), 0x0040_0008);
        assert_eq!(ex_style(0x0040_0008, false), 0x8);
        assert_eq!(ex_style(0x8, false), 0x8);
    }
}
