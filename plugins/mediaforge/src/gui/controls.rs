//! The Win32 wrappers the media pages share: controls, text, dialogs and small helpers.
use std::cell::Cell;
use std::ptr::null;
pub use windows_sys::Win32::{
    Foundation::*,
    UI::{Controls::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
use windows_sys::Win32::{
    Graphics::Gdi::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::HiDpi::GetDpiForSystem,
};

/// `TBM_GETPOS` is missing from windows-sys.
const TBM_GETPOS: u32 = 1024;

pub fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

pub fn from_w(b: &[u16]) -> String {
    String::from_utf16_lossy(&b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())])
}

/// Logical (96 dpi) pixels to physical.
pub fn px(v: i32) -> i32 {
    v * unsafe { GetDpiForSystem() } as i32 / 96
}

pub fn send(h: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    unsafe { SendMessageW(h, msg, wp, lp) }
}

pub fn post(h: HWND, msg: u32, wp: usize, lp: isize) {
    unsafe {
        PostMessageW(h, msg, wp, lp);
    }
}

pub fn text(h: HWND) -> String {
    let n = unsafe { GetWindowTextLengthW(h) } as usize;
    let mut b = vec![0u16; n + 1];
    unsafe { GetWindowTextW(h, b.as_mut_ptr(), b.len() as i32) };
    from_w(&b)
}

pub fn set_text(h: HWND, s: &str) {
    unsafe { SetWindowTextW(h, w(s).as_ptr()) };
}

pub fn font(face: &str, pt: i32) -> HFONT {
    unsafe { CreateFontW(-px(pt * 96 / 72), 0, 0, 0, 400, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, CLEARTYPE_QUALITY as u32, 0, w(face).as_ptr()) }
}

/// The shared control font ("Segoe UI" 9 pt), created once per thread.
pub fn ui_font() -> HFONT {
    thread_local!(static FONT: Cell<isize> = const { Cell::new(0) });
    FONT.with(|f| {
        if f.get() == 0 {
            f.set(font("Segoe UI", 9) as isize);
        }
        f.get() as HFONT
    })
}

pub fn msg_box(owner: HWND, s: &str, flags: u32) -> i32 {
    unsafe { MessageBoxW(owner, w(s).as_ptr(), w("MediaForge").as_ptr(), flags) }
}

pub fn error(owner: HWND, s: &str) {
    msg_box(owner, s, MB_ICONERROR);
}

fn inst() -> HINSTANCE {
    unsafe { GetModuleHandleW(null()) }
}

/// Creates a child control with the shared font.
pub fn ctl(parent: HWND, class: &str, label: &str, style: u32, ex: u32, id: usize) -> HWND {
    let h = unsafe {
        CreateWindowExW(ex, w(class).as_ptr(), w(label).as_ptr(), WS_CHILD | WS_VISIBLE | style, 0, 0, 0, 0, parent, id as HMENU, inst(), null())
    };
    send(h, WM_SETFONT, ui_font() as usize, 1);
    h
}

pub fn place(h: HWND, x: i32, y: i32, cx: i32, cy: i32) {
    unsafe {
        MoveWindow(h, x, y, cx.max(0), cy.max(0), 1);
    }
}

pub fn client(h: HWND) -> (i32, i32) {
    let mut r: RECT = unsafe { std::mem::zeroed() };
    unsafe {
        GetClientRect(h, &mut r);
    }
    (r.right - r.left, r.bottom - r.top)
}

pub fn show(h: HWND, on: bool) {
    unsafe {
        ShowWindow(h, if on { SW_SHOW } else { SW_HIDE });
    }
}

pub fn enable(h: HWND, on: bool) {
    unsafe {
        EnableWindow(h, on as i32);
    }
}

/// Fetches a child control of `parent` by its control ID.
pub fn at(parent: HWND, id: usize) -> HWND {
    unsafe { GetDlgItem(parent, id as i32) }
}

pub fn is_checked(h: HWND) -> bool {
    send(h, BM_GETCHECK, 0, 0) == BST_CHECKED as isize
}

pub fn set_checked(h: HWND, on: bool) {
    send(h, BM_SETCHECK, if on { BST_CHECKED } else { BST_UNCHECKED } as usize, 0);
}

pub fn combo_add(h: HWND, s: &str) {
    send(h, CB_ADDSTRING, 0, w(s).as_ptr() as isize);
}

pub fn combo_sel(h: HWND) -> Option<usize> {
    let i = send(h, CB_GETCURSEL, 0, 0);
    (i >= 0).then_some(i as usize)
}

pub fn combo_set(h: HWND, i: usize) {
    send(h, CB_SETCURSEL, i, 0);
}

pub fn list_add(h: HWND, s: &str) {
    send(h, LB_ADDSTRING, 0, w(s).as_ptr() as isize);
}

pub fn list_clear(h: HWND) {
    send(h, LB_RESETCONTENT, 0, 0);
}

pub fn track_set(h: HWND, min: i32, max: i32, pos: i32) {
    send(h, TBM_SETRANGEMIN, 1, min as isize);
    send(h, TBM_SETRANGEMAX, 1, max as isize);
    send(h, TBM_SETPOS, 1, pos as isize);
}

pub fn track_pos(h: HWND) -> i32 {
    send(h, TBM_GETPOS, 0, 0) as i32
}

/// Creates a progress bar whose position is set in thousandths (0..=1000).
pub fn progress(parent: HWND, id: usize) -> HWND {
    let h = ctl(parent, "msctls_progress32", "", PBS_SMOOTH, 0, id);
    send(h, PBM_SETRANGE32, 0, 1000);
    h
}

pub fn progress_set(h: HWND, permille: usize) {
    send(h, PBM_SETRANGE32, 0, 1000);
    send(h, PBM_SETPOS, permille.min(1000), 0);
}

pub fn edit(parent: HWND, label: &str, id: usize) -> HWND {
    ctl(parent, "EDIT", label, WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32, WS_EX_CLIENTEDGE, id)
}

pub fn label(parent: HWND, s: &str) -> HWND {
    ctl(parent, "STATIC", s, 0, 0, 0)
}

pub fn button(parent: HWND, s: &str, def: bool, id: usize) -> HWND {
    let kind = if def { BS_DEFPUSHBUTTON } else { BS_PUSHBUTTON };
    ctl(parent, "BUTTON", s, WS_TABSTOP | kind as u32, 0, id)
}

pub fn checkbox(parent: HWND, s: &str, id: usize) -> HWND {
    ctl(parent, "BUTTON", s, WS_TABSTOP | BS_AUTOCHECKBOX as u32, 0, id)
}

pub fn radio(parent: HWND, s: &str, id: usize) -> HWND {
    ctl(parent, "BUTTON", s, WS_TABSTOP | BS_AUTORADIOBUTTON as u32, 0, id)
}

pub fn combo(parent: HWND, id: usize, items: &[&str]) -> HWND {
    let h = ctl(parent, "COMBOBOX", "", WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST as u32, 0, id);
    for s in items {
        combo_add(h, s);
    }
    // A drop-down list shows an empty box until an item is selected; pick the first one so the
    // control always shows a valid default instead of looking broken.
    if !items.is_empty() {
        combo_set(h, 0);
    }
    h
}

pub fn track(parent: HWND, id: usize, min: i32, max: i32, pos: i32) -> HWND {
    let h = ctl(parent, "msctls_trackbar32", "", WS_TABSTOP | TBS_AUTOTICKS, 0, id);
    track_set(h, min, max, pos);
    h
}

pub fn listbox(parent: HWND, id: usize, style: u32) -> HWND {
    ctl(parent, "LISTBOX", "", WS_TABSTOP | WS_VSCROLL | style, WS_EX_CLIENTEDGE, id)
}

pub use super::dialogs::*;

