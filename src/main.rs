// WinForge installer (plugin-launcher.exe): a small dark Win32 window and a command line that install / remove the plugins.
// The plugin exes are embedded (payload.txt, build.rs); a cargo target\release build reads payload\ two levels up in the repository. Needs admin (see app.manifest).
//   main.rs     the plugin table (PLUGINS) and shared state;  install/  what each plugin changes and how it is undone
//   cli.rs      the command line;  ui.rs  the window
#![windows_subsystem = "windows"]
#![allow(unsafe_op_in_unsafe_fn)]
#[macro_use] extern crate winforge_common;
use winforge_common as i18n;
mod cli;
mod history;
mod install;
mod notify_ui; #[allow(dead_code)] mod prefs; mod preflight; // both are read by the manager UI (1.5)
mod recover;
mod selection;
mod task;
mod tx; // journal playback goes through it (M16)
mod ui;
mod update;
mod updater_ui;
use {cli::*, install::*, selection::*, ui::*, update::*};
use std::{
    cell::Cell,
    env, fs,
    io::Write,
    mem::{size_of, zeroed},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    ptr::{null, null_mut},
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
    },
    thread,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{
        Dwm::DwmSetWindowAttribute,
        Gdi::*,
        GdiPlus::{
            FillModeAlternate, GdipAddPathArc, GdipClosePathFigure, GdipCreateFromHDC, GdipCreateLineBrushFromRect, GdipCreatePath, GdipCreatePen1, GdipCreateSolidFill, GdipDeleteBrush, GdipDeleteGraphics, GdipDeletePath, GdipDeletePen, GdipDrawLines, GdipFillPath, GdipFillPolygon, GdipFillRectangle,
            GdipSetSmoothingMode, GdiplusStartup, GdiplusStartupInput, GpBrush, GpGraphics, GpLineGradient, GpPath, GpPen, GpSolidFill, LinearGradientModeForwardDiagonal, PointF, RectF, SmoothingModeAntiAlias, UnitPixel, WrapModeTileFlipXY,
        },
    },
    System::{Console::{ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_OUTPUT_HANDLE}, LibraryLoader::GetModuleHandleW},
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

const BG: u32 = rgb(32, 32, 32); // the dialogs, charcoal
const PANEL: u32 = rgb(40, 40, 40);
const BORDER: u32 = rgb(62, 62, 62);
const TEXT: u32 = rgb(240, 240, 240);
const DIM: u32 = rgb(160, 160, 160);
const ACCENT: u32 = rgb(118, 185, 0);
const GOOD: u32 = winforge_common::style::GOOD;
const BAD: u32 = winforge_common::style::BAD;
const WM_DONE: u32 = WM_APP + 1;
const WM_MOUSELEAVE: u32 = 0x02A3; // not exported by windows-sys under the enabled features

const fn rgb(r: u8, g: u8, b: u8) -> u32 { r as u32 | (g as u32) << 8 | (b as u32) << 16 }

include!("plugins.rs");

static BUSY: AtomicBool = AtomicBool::new(false);
static JOB: AtomicUsize = AtomicUsize::new(usize::MAX); // what BUSY is working on: plugin index, or PLUGINS.len() = rollback
static INSTALLED: [AtomicBool; PLUGINS.len()] = [const { AtomicBool::new(false) }; PLUGINS.len()];
/// Installed components whose files differ from the copies this installer carries: the Update page offers only these (#1411).
static STALE: [AtomicBool; PLUGINS.len()] = [const { AtomicBool::new(false) }; PLUGINS.len()];
fn refresh() {
    let mut check = update::StaleCheck::new();
    for ((p, f), stale) in PLUGINS.iter().zip(&INSTALLED).zip(&STALE) {
        let on = (p.installed)();
        f.store(on, Relaxed);
        stale.store(on && p.actions.is_some() && p.bulk && check.is_stale(p.name), Relaxed);
    }
}
// Initialized when the window opens. Refreshing installed state preserves the user's checkbox choices.
static SELECTED: [AtomicBool; PLUGINS.len()] = [const { AtomicBool::new(false) }; PLUGINS.len()];
static MSG: Mutex<(String, bool)> = Mutex::new((String::new(), true));
thread_local! { static SETTINGS: Cell<Option<usize>> = const { Cell::new(None) }; } // plugin whose settings panel is open
thread_local! { static HOVER: Cell<Option<usize>> = const { Cell::new(None) }; }

fn main() {
    winforge_common::launch::trust_env();
    let args: Vec<String> = winforge_common::launch::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--apply-uri") {
        let raw = args.get(1).map(String::as_str).unwrap_or("");
        if let Some(ver) = notify_ui::parse_apply_uri(raw) { notify_ui::launch_update(&ver); }
        return;
    }
    if args.first().map(String::as_str) == Some("--notify") {
        let ver = args.get(1).map(String::as_str).unwrap_or("latest");
        let force = cfg!(debug_assertions) && args.iter().any(|a| a == "--force");
        if !notify_ui::show(ver, force) { std::process::exit(NOTIFY_SUPPRESSED as i32); }
        return;
    }
    if args.first().map(String::as_str) == Some("--updater") {
        let demo = cfg!(debug_assertions) && args.iter().any(|a| a == "--demo-update");
        let apply = args.iter().position(|a| a == "--apply").and_then(|i| args.get(i + 1)).cloned();
        updater_ui::run(demo, apply);
        return;
    }
    if !args.is_empty() {
        std::process::exit(cli(&args));
    }
    refresh();
    reset_selection();
    unsafe {
        let (mut token, mut input): (usize, GdiplusStartupInput) = (0, zeroed());
        input.GdiplusVersion = 1;
        GdiplusStartup(&mut token, &input, null_mut());
        let hi = GetModuleHandleW(null());
        let cls = wide("WinForge");
        let wc = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: hi, hCursor: LoadCursorW(null_mut(), IDC_ARROW), lpszClassName: cls.as_ptr(), ..zeroed() };
        RegisterClassW(&wc);
        let s = ui::scale();
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let mut r = RECT { left: 0, top: 0, right: (WIN_W * s) as i32, bottom: (WIN_H * s) as i32 };
        AdjustWindowRect(&mut r, style, 0);
        let title = wide("WinForge");
        let hwnd = CreateWindowExW(0, cls.as_ptr(), title.as_ptr(), style | WS_VISIBLE, CW_USEDEFAULT, CW_USEDEFAULT, r.right - r.left, r.bottom - r.top, null_mut(), null_mut(), hi, null());
        winforge_common::icons::apply(hwnd, 1);
        let h = hwnd as isize;
        winforge_common::rtl::apply(h);
        thread::spawn(move || {
            if update::look_for_update().is_some() {
                InvalidateRect(h as HWND, null(), 0);
            }
        });
        DwmSetWindowAttribute(hwnd, 20, &1i32 as *const i32 as *const _, 4); // dark title bar
        DwmSetWindowAttribute(hwnd, 35, &ui::HEAD as *const u32 as *const _, 4); // caption colour = the header's (Win11; ignored on Win10)
        let mut m: MSG = zeroed();
        while winforge_common::msg::next(&mut m) {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}
