//! Preview widget: draws an image scaled to fit, an optional selection frame, and reports mouse input.
use super::controls::*;
use image::DynamicImage;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::mem::{size_of, zeroed};
use std::ptr::null;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;

struct Shot {
    px: Vec<u8>,
    w: u32,
    h: u32,
    sel: Option<(u32, u32, u32, u32)>,
}

thread_local! {
    static SHOTS: RefCell<HashMap<isize, Shot>> = RefCell::new(HashMap::new());
    static REGISTERED: Cell<bool> = const { Cell::new(false) };
}

fn class_name() -> Vec<u16> {
    w("MfPreview")
}

/// Converts an image to top-down BGRA; transparent areas are composited over a checkerboard.
pub fn to_bgra(img: &DynamicImage) -> (Vec<u8>, u32, u32) {
    let rgba = img.to_rgba8();
    let (w, h) = (rgba.width(), rgba.height());
    let mut out = vec![0u8; (w as usize) * (h as usize) * 4];
    for y in 0..h {
        for x in 0..w {
            let p = rgba.get_pixel(x, y);
            let i = ((y as usize) * (w as usize) + x as usize) * 4;
            let a = p[3] as u32;
            let (r, g, b) = if a == 255 {
                (p[0], p[1], p[2])
            } else {
                let c = if ((x / 16) + (y / 16)) % 2 == 0 { 210u32 } else { 160u32 };
                let mix = |v: u8| ((v as u32 * a + c * (255 - a)) / 255) as u8;
                (mix(p[0]), mix(p[1]), mix(p[2]))
            };
            out[i] = b;
            out[i + 1] = g;
            out[i + 2] = r;
            out[i + 3] = 255;
        }
    }
    (out, w, h)
}

/// Fits `w`x`h` inside `cw`x`ch` and returns (offset x, offset y, scale).
pub fn fit(cw: f64, ch: f64, w: f64, h: f64) -> (f64, f64, f64) {
    if w <= 0.0 || h <= 0.0 || cw <= 0.0 || ch <= 0.0 {
        return (0.0, 0.0, 1.0);
    }
    let s = (cw / w).min(ch / h);
    ((cw - w * s) / 2.0, (ch - h * s) / 2.0, s)
}

pub fn create(parent: HWND, id: usize) -> HWND {
    let c = class_name();
    REGISTERED.with(|r| {
        if !r.get() {
            let hinst = unsafe { GetModuleHandleW(null()) };
            let wc = WNDCLASSW {
                style: CS_DBLCLKS,
                lpfnWndProc: Some(proc),
                hInstance: hinst,
                hCursor: unsafe { LoadCursorW(std::ptr::null_mut(), IDC_ARROW) },
                lpszClassName: c.as_ptr(),
                ..unsafe { zeroed() }
            };
            unsafe { RegisterClassW(&wc) };
            r.set(true);
        }
    });
    unsafe {
        CreateWindowExW(0, c.as_ptr(), null(), WS_CHILD | WS_VISIBLE | WS_BORDER, 0, 0, 0, 0, parent, id as HMENU, GetModuleHandleW(null()), null())
    }
}

pub fn set_image(h: HWND, img: &DynamicImage) {
    let (px, w, hh) = to_bgra(img);
    SHOTS.with(|m| {
        m.borrow_mut().insert(h as isize, Shot { px, w, h: hh, sel: None });
    });
    unsafe { InvalidateRect(h, null(), 1) };
}

pub fn clear(h: HWND) {
    SHOTS.with(|m| {
        m.borrow_mut().remove(&(h as isize));
    });
    unsafe { InvalidateRect(h, null(), 0) };
}

pub fn set_sel(h: HWND, sel: Option<(u32, u32, u32, u32)>) {
    SHOTS.with(|m| {
        if let Some(s) = m.borrow_mut().get_mut(&(h as isize)) {
            s.sel = sel;
        }
    });
    unsafe { InvalidateRect(h, null(), 0) };
}

unsafe fn paint(hwnd: HWND) {
    let mut ps: PAINTSTRUCT = zeroed();
    let dc = BeginPaint(hwnd, &mut ps);
    let (cw, ch) = client(hwnd);
    let bg = CreateSolidBrush(0x001E_1A1A);
    let rc = RECT { left: 0, top: 0, right: cw, bottom: ch };
    FillRect(dc, &rc, bg);
    DeleteObject(bg);
    SHOTS.with(|m| {
        if let Ok(map) = m.try_borrow() {
            if let Some(s) = map.get(&(hwnd as isize)) {
                draw_shot(dc, s, cw, ch);
            }
        }
    });
    EndPaint(hwnd, &ps);
}

unsafe fn draw_shot(dc: HDC, s: &Shot, cw: i32, ch: i32) {
    if s.w == 0 || s.h == 0 {
        return;
    }
    let (ox, oy, sc) = fit(cw as f64, ch as f64, s.w as f64, s.h as f64);
    let (dx, dy) = (ox.round() as i32, oy.round() as i32);
    let dw = (s.w as f64 * sc).round() as i32;
    let dh = (s.h as f64 * sc).round() as i32;
    let mut bi: BITMAPINFO = zeroed();
    bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    bi.bmiHeader.biWidth = s.w as i32;
    bi.bmiHeader.biHeight = -(s.h as i32);
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    bi.bmiHeader.biCompression = BI_RGB;
    SetStretchBltMode(dc, HALFTONE);
    SetBrushOrgEx(dc, 0, 0, std::ptr::null_mut());
    StretchDIBits(dc, dx, dy, dw, dh, 0, 0, s.w as i32, s.h as i32, s.px.as_ptr() as *const _, &bi, DIB_RGB_COLORS, SRCCOPY);
    if let Some((sx, sy, sw, sh)) = s.sel {
        let left = dx + (sx as f64 * sc).round() as i32;
        let top = dy + (sy as f64 * sc).round() as i32;
        let r = RECT { left, top, right: left + (sw as f64 * sc).round() as i32, bottom: top + (sh as f64 * sc).round() as i32 };
        let pen = CreateSolidBrush(0x0050_50FF);
        FrameRect(dc, &r, pen);
        DeleteObject(pen);
    }
}

unsafe fn report(hwnd: HWND, ev: usize, lp: LPARAM) {
    let mx = (lp & 0xffff) as i16 as i32;
    let my = ((lp >> 16) & 0xffff) as i16 as i32;
    let (cw, ch) = client(hwnd);
    let coords = SHOTS.with(|m| -> Option<(u32, u32)> {
        let map = m.borrow();
        let s = map.get(&(hwnd as isize))?;
        if s.w == 0 || s.h == 0 {
            return None;
        }
        let (ox, oy, sc) = fit(cw as f64, ch as f64, s.w as f64, s.h as f64);
        let ix = (((mx as f64 - ox) / sc).floor() as i64).clamp(0, s.w as i64 - 1) as u32;
        let iy = (((my as f64 - oy) / sc).floor() as i64).clamp(0, s.h as i64 - 1) as u32;
        Some((ix, iy))
    });
    if let Some((ix, iy)) = coords {
        send(GetParent(hwnd), super::WM_PREVIEW_EVENT, ev, (ix as isize) | ((iy as isize) << 16));
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_SIZE => {
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_PAINT => {
            paint(hwnd);
            0
        }
        WM_LBUTTONDOWN => {
            SetCapture(hwnd);
            report(hwnd, super::EV_DOWN, lp);
            0
        }
        WM_MOUSEMOVE => {
            if GetCapture() == hwnd {
                report(hwnd, super::EV_MOVE, lp);
            }
            0
        }
        WM_LBUTTONUP => {
            if GetCapture() == hwnd {
                ReleaseCapture();
                report(hwnd, super::EV_UP, lp);
            }
            0
        }
        WM_NCDESTROY => {
            SHOTS.with(|m| {
                m.borrow_mut().remove(&(hwnd as isize));
            });
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_centers_inside_the_box() {
        let (ox, oy, s) = fit(200.0, 100.0, 100.0, 100.0);
        assert!((s - 1.0).abs() < 1e-9);
        assert!((ox - 50.0).abs() < 1e-9);
        assert!(oy.abs() < 1e-9);
        assert_eq!(fit(0.0, 100.0, 10.0, 10.0), (0.0, 0.0, 1.0));
        let (_, oy2, s2) = fit(100.0, 100.0, 200.0, 100.0);
        assert!((s2 - 0.5).abs() < 1e-9);
        assert!((oy2 - 25.0).abs() < 1e-9);
    }

    #[test]
    fn bgra_opaque_and_transparent_pixels() {
        let mut img = image::RgbaImage::new(2, 2);
        img.put_pixel(0, 0, image::Rgba([10, 20, 30, 255]));
        img.put_pixel(1, 1, image::Rgba([0, 0, 0, 0]));
        let (px, w, h) = to_bgra(&DynamicImage::ImageRgba8(img));
        assert_eq!((w, h), (2, 2));
        assert_eq!(&px[0..4], &[30, 20, 10, 255]);
        let i = (2 + 1) * 4;
        assert_eq!(&px[i..i + 4], &[210, 210, 210, 255]);
    }
}
