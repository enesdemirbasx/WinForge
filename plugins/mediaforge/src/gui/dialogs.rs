//! File and folder pickers: the common dialogs wrapped into `Option<PathBuf>` / `Vec<PathBuf>`.
use super::controls::{from_w, w, HWND};
use std::path::PathBuf;
use std::ptr::null_mut;
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::UI::Controls::Dialogs::*;
use windows_sys::Win32::UI::Shell::{BIF_NEWDIALOGSTYLE, BIF_RETURNONLYFSDIRS, BROWSEINFOW, SHBrowseForFolderW, SHGetPathFromIDListW};

/// `A|*.a|B|*.b` -> UTF-16 `A\0*.a\0B\0*.b\0\0`.
fn flt(filter: &str) -> Vec<u16> {
    let mut out: Vec<u16> = Vec::new();
    for c in filter.chars() {
        if c == '|' {
            out.push(0);
        } else {
            let mut b = [0u16; 2];
            out.extend_from_slice(c.encode_utf16(&mut b));
        }
    }
    out.push(0);
    out.push(0);
    out
}

fn open_dialog(owner: HWND, title: &str, filter: &str, buf: &mut [u16], flags: u32) -> bool {
    let f = flt(filter);
    let t = w(title);
    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = owner;
    ofn.lpstrFilter = f.as_ptr();
    ofn.lpstrFile = buf.as_mut_ptr();
    ofn.nMaxFile = buf.len() as u32;
    ofn.lpstrTitle = t.as_ptr();
    ofn.Flags = flags | OFN_EXPLORER | OFN_HIDEREADONLY | OFN_NOCHANGEDIR;
    unsafe { GetOpenFileNameW(&mut ofn) != 0 }
}

fn text_from_path_buffer(buf: &[u16]) -> Option<PathBuf> {
    let s = from_w(buf);
    (!s.is_empty()).then(|| PathBuf::from(s))
}

pub fn open_file(owner: HWND, title: &str, filter: &str) -> Option<PathBuf> {
    let mut buf = vec![0u16; 4096];
    if !open_dialog(owner, title, filter, &mut buf, OFN_FILEMUSTEXIST) {
        return None;
    }
    text_from_path_buffer(&buf)
}

pub fn open_files(owner: HWND, title: &str, filter: &str) -> Vec<PathBuf> {
    let mut buf = vec![0u16; 65536];
    if !open_dialog(owner, title, filter, &mut buf, OFN_FILEMUSTEXIST | OFN_ALLOWMULTISELECT) {
        return Vec::new();
    }
    let mut parts: Vec<String> = Vec::new();
    let mut i = 0;
    while i < buf.len() && buf[i] != 0 {
        let start = i;
        while i < buf.len() && buf[i] != 0 {
            i += 1;
        }
        parts.push(String::from_utf16_lossy(&buf[start..i]));
        i += 1;
    }
    match parts.len() {
        0 => Vec::new(),
        1 => vec![PathBuf::from(&parts[0])],
        _ => {
            let dir = PathBuf::from(&parts[0]);
            parts[1..].iter().map(|n| dir.join(n)).collect()
        }
    }
}

pub fn pick_folder(owner: HWND, title: &str) -> Option<PathBuf> {
    unsafe {
        let mut disp = [0u16; 260];
        let t = w(title);
        let bi = BROWSEINFOW {
            hwndOwner: owner,
            pidlRoot: null_mut(),
            pszDisplayName: disp.as_mut_ptr(),
            lpszTitle: t.as_ptr(),
            ulFlags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE,
            lpfn: None,
            lParam: 0,
            iImage: 0,
        };
        let pidl = SHBrowseForFolderW(&bi);
        if pidl.is_null() {
            return None;
        }
        let mut path = [0u16; 260];
        let ok = SHGetPathFromIDListW(pidl, path.as_mut_ptr());
        CoTaskMemFree(pidl as *const _);
        if ok == 0 { None } else { Some(PathBuf::from(from_w(&path))) }
    }
}
