//! Main window: tab control, page child windows and message routing.
use super::controls::*;
use super::*;
use crate::m;
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Graphics::Gdi::{COLOR_BTNFACE, HBRUSH, MapWindowPoints, UpdateWindow};
use windows_sys::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::{DragAcceptFiles, DragFinish, DragQueryFileW, HDROP};

const CLASS_MAIN: &str = "MediaForgeMain";
const CLASS_PAGE: &str = "MfPage";

fn make_pages() -> Vec<Box<dyn Page>> {
    vec![
        Box::new(convert::ConvertPage::new()),
        Box::new(photo::PhotoPage::new()),
        Box::new(bg::BgPage::new()),
        Box::new(video::VideoPage::new()),
        Box::new(jobs::JobsPage::new()),
    ]
}

fn register_page_class() {
    let hinst = unsafe { GetModuleHandleW(null()) };
    let c = w(CLASS_PAGE);
    let wc = WNDCLASSW {
        lpfnWndProc: Some(page_proc),
        hInstance: hinst,
        hCursor: unsafe { LoadCursorW(null_mut(), IDC_ARROW) },
        hbrBackground: (COLOR_BTNFACE + 1) as usize as HBRUSH,
        lpszClassName: c.as_ptr(),
        ..unsafe { zeroed() }
    };
    unsafe { RegisterClassW(&wc) };
}

unsafe fn build(hwnd: HWND) {
    let icc = INITCOMMONCONTROLSEX { dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32, dwICC: ICC_BAR_CLASSES | ICC_TAB_CLASSES };
    InitCommonControlsEx(&icc);
    let hinst = GetModuleHandleW(null());
    let tabs = ctl(hwnd, "SysTabControl32", "", TCS_HOTTRACK, 0, 100);
    TABS.set(tabs as isize);
    let names = [
        m!("Конвертер", "Convert", tr: "Dönüştür", tw: "轉換"),
        m!("Фото", "Photo", tr: "Fotoğraf", tw: "照片"),
        m!("Фон", "Background", tr: "Arka Plan", tw: "背景"),
        m!("Видео", "Video", tr: "Video", tw: "影片"),
        m!("Задачи", "Jobs", tr: "İşler", tw: "任務"),
    ];
    for (i, name) in names.iter().enumerate() {
        let mut t = w(name);
        let item = TCITEMW { mask: TCIF_TEXT, pszText: t.as_mut_ptr(), ..zeroed() };
        send(tabs, TCM_INSERTITEMW, i, &item as *const TCITEMW as isize);
    }
    register_page_class();
    let cls = w(CLASS_PAGE);
    PAGES.with(|p| *p.borrow_mut() = make_pages().into_iter().map(Some).collect());
    PAGE_HWNDS.with(|v| v.borrow_mut().clear());
    for i in 0..names.len() {
        let ph = CreateWindowExW(0, cls.as_ptr(), null(), WS_CHILD | WS_CLIPCHILDREN, 0, 0, 0, 0, hwnd, (1000 + i) as HMENU, hinst, i as *mut c_void);
        PAGE_HWNDS.with(|v| v.borrow_mut().push(ph as isize));
    }
    DragAcceptFiles(hwnd, 1);
    layout_main(hwnd);
    show_tab(hwnd, 0);
}

fn layout_main(hwnd: HWND) {
    let tabs = TABS.get() as HWND;
    if tabs.is_null() {
        return;
    }
    let (cw, ch) = client(hwnd);
    let m = px(8);
    place(tabs, m, m, cw - 2 * m, ch - 2 * m);
    let mut r: RECT = unsafe { zeroed() };
    unsafe {
        GetWindowRect(tabs, &mut r);
        MapWindowPoints(null_mut(), hwnd, &mut r as *mut RECT as *mut POINT, 2);
    }
    send(tabs, TCM_ADJUSTRECT, 0, &mut r as *mut RECT as isize);
    let (x, y, ww, hh) = (r.left, r.top, r.right - r.left, r.bottom - r.top);
    let phs = PAGE_HWNDS.with(|v| v.borrow().clone());
    for ph in &phs {
        place(*ph as HWND, x, y, ww, hh);
    }
    let cur = CUR.get();
    if cur < phs.len() {
        with_page(cur, |p| p.layout(ww, hh));
    }
}

fn show_tab(hwnd: HWND, i: usize) {
    let phs = PAGE_HWNDS.with(|v| v.borrow().clone());
    if i >= phs.len() {
        return;
    }
    CUR.set(i);
    for (j, ph) in phs.iter().enumerate() {
        show(*ph as HWND, j == i);
    }
    layout_main(hwnd);
    with_page(i, |p| p.activate());
}

fn current_tab() -> Option<usize> {
    let i = send(TABS.get() as HWND, TCM_GETCURSEL, 0, 0);
    (i >= 0).then_some(i as usize)
}

unsafe fn handle_drop(hdrop: HDROP) {
    let n = DragQueryFileW(hdrop, u32::MAX, null_mut(), 0);
    let mut files = Vec::new();
    for i in 0..n {
        let len = DragQueryFileW(hdrop, i, null_mut(), 0) as usize;
        let mut buf = vec![0u16; len + 1];
        DragQueryFileW(hdrop, i, buf.as_mut_ptr(), buf.len() as u32);
        files.push(PathBuf::from(from_w(&buf)));
    }
    DragFinish(hdrop);
    let cur = CUR.get();
    if cur != usize::MAX {
        with_page(cur, |p| p.drop_files(files));
    }
}

unsafe extern "system" fn main_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            build(hwnd);
            0
        }
        WM_SIZE => {
            layout_main(hwnd);
            0
        }
        WM_GETMINMAXINFO => {
            let mm = lp as *mut MINMAXINFO;
            (*mm).ptMinTrackSize = POINT { x: px(780), y: px(580) };
            0
        }
        WM_NOTIFY => {
            let nm = lp as *const NMHDR;
            if (*nm).hwndFrom == TABS.get() as HWND && (*nm).code == TCN_SELCHANGE {
                if let Some(i) = current_tab() {
                    show_tab(hwnd, i);
                }
            }
            0
        }
        WM_COMMAND => {
            let cur = CUR.get();
            if cur != usize::MAX {
                with_page(cur, |p| p.command(wp & 0xffff, ((wp >> 16) & 0xffff) as u16));
            }
            0
        }
        WM_HSCROLL => {
            let h = lp as HWND;
            let id = if h.is_null() { -1 } else { GetWindowLongPtrW(h, GWLP_ID) as i32 };
            let cur = CUR.get();
            if cur != usize::MAX {
                with_page(cur, |p| p.hscroll(id, (wp & 0xffff) as u32, (wp & 0xffff) as i16 as i32));
            }
            0
        }
        WM_DROPFILES => {
            handle_drop(wp as HDROP);
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe extern "system" fn page_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            let cs = lp as *const CREATESTRUCTW;
            let idx = (*cs).lpCreateParams as usize;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, idx as isize);
            with_page(idx, |p| p.create(hwnd));
            0
        }
        WM_COMMAND | WM_HSCROLL | WM_PREVIEW_EVENT | WM_JOB_PROGRESS | WM_JOB_DONE => {
            let idx = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as usize;
            if idx == usize::MAX {
                return DefWindowProcW(hwnd, msg, wp, lp);
            }
            match msg {
                WM_COMMAND => with_page(idx, |p| p.command(wp & 0xffff, ((wp >> 16) & 0xffff) as u16)),
                WM_HSCROLL => {
                    let h = lp as HWND;
                    let id = if h.is_null() { -1 } else { GetWindowLongPtrW(h, GWLP_ID) as i32 };
                    with_page(idx, |p| p.hscroll(id, (wp & 0xffff) as u32, (wp & 0xffff) as i16 as i32));
                }
                WM_PREVIEW_EVENT => {
                    let ev = wp;
                    let x = (lp & 0xffff) as i16 as i32;
                    let y = ((lp >> 16) & 0xffff) as i16 as i32;
                    with_page(idx, |p| p.preview_event(ev, x, y));
                }
                _ => with_page(idx, |p| p.thread_msg(msg, wp, lp)),
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

pub fn run() -> i32 {
    unsafe {
        CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        let hinst = GetModuleHandleW(null());
        let c = w(CLASS_MAIN);
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
            lpfnWndProc: Some(main_proc),
            hInstance: hinst,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_BTNFACE + 1) as usize as HBRUSH,
            lpszClassName: c.as_ptr(),
            ..zeroed()
        };
        RegisterClassW(&wc);
        let p = winforge_common::place::centered(px(920), px(660));
        let title = w(m!(
            "MediaForge — студия WinForge",
            "MediaForge — WinForge Media Studio",
            tr: "MediaForge — WinForge Medya Stüdyosu",
            tw: "MediaForge — WinForge 媒體工作室"
        ));
        let hwnd = CreateWindowExW(0, c.as_ptr(), title.as_ptr(), WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN, p.x, p.y, p.w, p.h, null_mut(), null_mut(), hinst, null());
        if hwnd.is_null() {
            CoUninitialize();
            return 1;
        }
        winforge_common::rtl::apply(hwnd as isize);
        winforge_common::icons::apply(hwnd, 1);
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        let mut msg: MSG = zeroed();
        while winforge_common::msg::next(&mut msg) {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        CoUninitialize();
        msg.wParam as i32
    }
}
