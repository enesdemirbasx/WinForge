//! Photo editor tab: live preview, rotate/flip/crop, tone sliders, presets, watermark and export.
use super::controls::*;
use super::*;
use crate::formats::{self, Backend};
use crate::m;
use crate::photo as ph;

pub(super) const OPEN: usize = 1100;
pub(super) const SAVE: usize = 1101;
const RESET: usize = 1102;
const ROT_L: usize = 1103;
const ROT_R: usize = 1104;
const FLIP_H: usize = 1105;
const FLIP_V: usize = 1106;
const PREVIEW: usize = 1107;
pub(super) const BR: usize = 1110;
pub(super) const CO: usize = 1111;
pub(super) const SA: usize = 1112;
pub(super) const BL: usize = 1113;
pub(super) const SH: usize = 1114;
pub(super) const OP: usize = 1115;
pub(super) const PRESET: usize = 1116;
pub(super) const WM: usize = 1117;
pub(super) const CORNER: usize = 1118;
pub(super) const FMT: usize = 1119;
pub(super) const QUAL: usize = 1120;
pub(super) const BGE: usize = 1121;
const BAR: usize = 1122;
pub(super) const L_BR: usize = 1130;
pub(super) const L_CO: usize = 1131;
pub(super) const L_SA: usize = 1132;
pub(super) const L_BL: usize = 1133;
pub(super) const L_SH: usize = 1134;
pub(super) const L_OP: usize = 1135;
const S_LBR: usize = 1140;
const S_LCO: usize = 1141;
const S_LSA: usize = 1142;
const S_LBL: usize = 1143;
const S_LSH: usize = 1144;
const S_LPRE: usize = 1145;
const S_LWM: usize = 1146;
const S_LCOR: usize = 1147;
const S_LOP: usize = 1148;
const S_LFMT: usize = 1149;
const S_LQUAL: usize = 1150;
const S_LBG: usize = 1151;

pub(super) const PRESETS: &[&str] = &["none", "grayscale", "sepia", "invert", "warm", "cool", "vintage", "auto"];
pub(super) const CORNERS: &[&str] = &["tl", "tr", "bl", "br", "center"];

fn nil() -> HWND {
    std::ptr::null_mut()
}

pub(super) fn rust_fmts() -> Vec<&'static formats::Format> {
    formats::FORMATS.iter().filter(|f| f.backend == Backend::RustImage).collect()
}

fn make_slider(h: HWND, track_id: usize, val_id: usize, lbl_id: usize, min: i32, max: i32, pos: i32, caption: &str) {
    ctl(h, "STATIC", caption, 0, 0, lbl_id);
    ctl(h, "STATIC", &pos.to_string(), 0, 0, val_id);
    track(h, track_id, min, max, pos);
}

pub struct PhotoPage {
    pub(super) hwnd: HWND,
    pub(super) preview: HWND,
    pub(super) bar: HWND,
    pub(super) status: HWND,
    pub(super) img: Option<Loaded>,
    pub(super) sel_start: Option<(u32, u32)>,
    pub(super) sel: Option<(u32, u32, u32, u32)>,
    pub(super) dragging: bool,
    pub(super) busy: bool,
}

impl PhotoPage {
    pub fn new() -> Self {
        let n = nil;
        Self { hwnd: n(), preview: n(), bar: n(), status: n(), img: None, sel_start: None, sel: None, dragging: false, busy: false }
    }
}

impl Page for PhotoPage {
    fn create(&mut self, h: HWND) {
        self.hwnd = h;
        let m0 = px(12);
        let mut x = m0;
        let mut tb = |text: &str, id: usize, def: bool| {
            let b = button(h, text, def, id);
            place(b, x, m0, px(84), px(28));
            x += px(88);
            b
        };
        tb(m!("Открыть...", "Open...", tr: "Aç...", tw: "開啟…"), OPEN, false);
        tb(m!("Сохранить", "Save", tr: "Kaydet", tw: "儲存"), SAVE, true);
        tb(m!("Сброс", "Reset", tr: "Sıfırla", tw: "重設"), RESET, false);
        tb(m!("Влево 90°", "Left 90°", tr: "Sola 90°", tw: "左轉 90°"), ROT_L, false);
        tb(m!("Вправо 90°", "Right 90°", tr: "Sağa 90°", tw: "右轉 90°"), ROT_R, false);
        tb(m!("Отразить Г", "Flip H", tr: "Ayna Y", tw: "水平翻轉"), FLIP_H, false);
        tb(m!("Отразить В", "Flip V", tr: "Ayna X", tw: "垂直翻轉"), FLIP_V, false);
        self.preview = render::create(h, PREVIEW);
        make_slider(h, BR, L_BR, S_LBR, -100, 100, 0, m!("Яркость", "Brightness", tr: "Parlaklık", tw: "亮度"));
        make_slider(h, CO, L_CO, S_LCO, -100, 100, 0, m!("Контраст", "Contrast", tr: "Kontrast", tw: "對比"));
        make_slider(h, SA, L_SA, S_LSA, -100, 100, 0, m!("Насыщенность", "Saturation", tr: "Doygunluk", tw: "飽和度"));
        make_slider(h, BL, L_BL, S_LBL, 0, 50, 0, m!("Размытие", "Blur", tr: "Bulanıklık", tw: "模糊"));
        make_slider(h, SH, L_SH, S_LSH, 0, 100, 0, m!("Резкость", "Sharpen", tr: "Keskinlik", tw: "銳利化"));
        ctl(h, "STATIC", m!("Эффект", "Preset", tr: "Efekt", tw: "預設效果"), 0, 0, S_LPRE);
        combo(h, PRESET, PRESETS);
        ctl(h, "STATIC", m!("Подпись", "Watermark", tr: "Filigran yazısı", tw: "浮水印文字"), 0, 0, S_LWM);
        edit(h, "", WM);
        ctl(h, "STATIC", m!("Угол", "Corner", tr: "Köşe", tw: "角落"), 0, 0, S_LCOR);
        let corner = combo(h, CORNER, CORNERS);
        // The CLI default watermark corner is bottom-right, so start the list there too.
        if let Some(i) = CORNERS.iter().position(|c| *c == "br") {
            combo_set(corner, i);
        }
        make_slider(h, OP, L_OP, S_LOP, 0, 255, 200, m!("Непрозрачность", "Opacity", tr: "Opaklık", tw: "不透明度"));
        ctl(h, "STATIC", m!("Формат", "Format", tr: "Biçim", tw: "格式"), 0, 0, S_LFMT);
        ctl(h, "STATIC", m!("Качество", "Quality", tr: "Kalite", tw: "品質"), 0, 0, S_LQUAL);
        ctl(h, "STATIC", m!("Фон", "Background", tr: "Arka plan", tw: "背景"), 0, 0, S_LBG);
        let items: Vec<String> = rust_fmts().iter().map(|f| format!("{} — {}", f.id, f.label)).collect();
        let refs: Vec<&str> = items.iter().map(|s| s.as_str()).collect();
        let f = combo(h, FMT, &refs);
        if let Some(i) = rust_fmts().iter().position(|x| x.id == "png") {
            combo_set(f, i);
        }
        edit(h, "92", QUAL);
        edit(h, "FFFFFF", BGE);
        self.bar = progress(h, BAR);
        self.status = label(h, "");
    }

    fn layout(&mut self, w: i32, h: i32) {
        let m = px(12);
        let status_y = h - m - px(20);
        let bar_y = status_y - px(6) - px(16);
        let top = m + px(28) + px(8);
        let pw = px(286);
        let rx = w - m - pw;
        let pv_h = (bar_y - px(8) - top).max(px(80));
        place(self.preview, m, top, (rx - px(12) - m).max(px(120)), pv_h);
        place(self.bar, m, bar_y, (w - 2 * m).max(px(80)), px(16));
        place(self.status, m, status_y, w - 2 * m, px(20));
        let mut y = top;
        for (lbl, val, tr) in [(S_LBR, L_BR, BR), (S_LCO, L_CO, CO), (S_LSA, L_SA, SA), (S_LBL, L_BL, BL), (S_LSH, L_SH, SH)] {
            place(at(self.hwnd, lbl), rx, y, pw - px(50), px(16));
            place(at(self.hwnd, val), rx + pw - px(46), y, px(46), px(16));
            place(at(self.hwnd, tr), rx, y + px(16), pw, px(26));
            y += px(46);
        }
        y += px(4);
        place(at(self.hwnd, S_LPRE), rx, y, pw, px(16));
        place(at(self.hwnd, PRESET), rx, y + px(17), pw, px(140));
        y += px(44);
        place(at(self.hwnd, S_LWM), rx, y, pw, px(16));
        place(at(self.hwnd, WM), rx, y + px(17), pw, px(22));
        y += px(44);
        place(at(self.hwnd, S_LCOR), rx, y, pw, px(16));
        place(at(self.hwnd, CORNER), rx, y + px(17), pw, px(120));
        y += px(44);
        place(at(self.hwnd, S_LOP), rx, y, pw - px(50), px(16));
        place(at(self.hwnd, L_OP), rx + pw - px(46), y, px(46), px(16));
        place(at(self.hwnd, OP), rx, y + px(16), pw, px(26));
        y += px(48);
        place(at(self.hwnd, S_LFMT), rx, y, px(100), px(16));
        place(at(self.hwnd, S_LQUAL), rx + px(104), y, px(56), px(16));
        place(at(self.hwnd, S_LBG), rx + px(164), y, pw - px(164), px(16));
        place(at(self.hwnd, FMT), rx, y + px(17), px(100), px(120));
        place(at(self.hwnd, QUAL), rx + px(104), y + px(17), px(56), px(22));
        place(at(self.hwnd, BGE), rx + px(164), y + px(17), px(70), px(22));
    }

    fn command(&mut self, id: usize, code: u16) {
        if id == WM && code == EN_CHANGE as u16 {
            self.refresh();
            return;
        }
        let clicked = code == BN_CLICKED as u16;
        let changed = code == CBN_SELCHANGE as u16;
        match id {
            OPEN if clicked => {
                let filter = m!(
                    "Изображения|*.png;*.jpg;*.jpeg;*.bmp;*.webp;*.gif;*.ico;*.tga;*.tif;*.tiff;*.pnm|Все файлы|*.*",
                    "Images|*.png;*.jpg;*.jpeg;*.bmp;*.webp;*.gif;*.ico;*.tga;*.tif;*.tiff;*.pnm|All files|*.*",
                    tr: "Görseller|*.png;*.jpg;*.jpeg;*.bmp;*.webp;*.gif;*.ico;*.tga;*.tif;*.tiff;*.pnm|Tüm dosyalar|*.*",
                    tw: "圖片|*.png;*.jpg;*.jpeg;*.bmp;*.webp;*.gif;*.ico;*.tga;*.tif;*.tiff;*.pnm|所有檔案|*.*"
                );
                let title = m!("Открыть изображение", "Open image", tr: "Görüntü aç", tw: "開啟圖片");
                if let Some(p) = open_file(self.hwnd, title, filter) {
                    self.open_path(&p);
                }
            }
            SAVE if clicked => self.save_now(),
            RESET if clicked => {
                if self.img.is_some() {
                    self.reset_controls();
                    self.refresh();
                    self.show_info();
                }
            }
            ROT_L | ROT_R | FLIP_H | FLIP_V if clicked => {
                if let Some(img) = self.img.as_mut() {
                    let out = match id {
                        ROT_L => ph::rotate(&img.full, 270),
                        ROT_R => ph::rotate(&img.full, 90),
                        FLIP_H => ph::flip(&img.full, true),
                        _ => ph::flip(&img.full, false),
                    };
                    img.set(out);
                    self.refresh();
                    self.show_info();
                }
            }
            PRESET | CORNER if changed => self.refresh(),
            _ => {}
        }
    }

    fn hscroll(&mut self, id: i32, code: u32, _pos: i32) {
        let pairs = [(BR, L_BR), (CO, L_CO), (SA, L_SA), (BL, L_BL), (SH, L_SH), (OP, L_OP)];
        let Some(&(track, lbl)) = pairs.iter().find(|(tid, _)| *tid as i32 == id) else { return };
        let v = track_pos(at(self.hwnd, track));
        set_text(at(self.hwnd, lbl), &v.to_string());
        if code != SB_THUMBTRACK as u32 {
            self.refresh();
        }
    }

    fn preview_event(&mut self, ev: usize, x: i32, y: i32) {
        if self.img.is_none() || x < 0 || y < 0 {
            return;
        }
        let (x, y) = (x as u32, y as u32);
        match ev {
            EV_DOWN => {
                self.dragging = true;
                self.sel_start = Some((x, y));
                self.sel = None;
                render::set_sel(self.preview, None);
            }
            EV_MOVE if self.dragging => {
                let Some((sx, sy)) = self.sel_start else { return };
                let (x0, y0) = (sx.min(x), sy.min(y));
                let (x1, y1) = (sx.max(x), sy.max(y));
                let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
                if w < 3 || h < 3 {
                    self.sel = None;
                    render::set_sel(self.preview, None);
                    return;
                }
                self.sel = Some((x0, y0, w, h));
                render::set_sel(self.preview, self.sel);
            }
            EV_UP if self.dragging => {
                self.dragging = false;
                let Some((x0, y0, w, h)) = self.sel.take() else { return };
                render::set_sel(self.preview, None);
                let Some(img) = self.img.as_ref() else { return };
                let (Some(a), Some(b)) = (img.to_full(x0, y0), img.to_full(x0 + w - 1, y0 + h - 1)) else { return };
                let out = ph::crop(&img.full, a.0, a.1, b.0 - a.0 + 1, b.1 - a.1 + 1);
                match out {
                    Ok(full) => {
                        if let Some(img) = self.img.as_mut() {
                            img.set(full);
                        }
                        self.refresh();
                        self.show_info();
                    }
                    Err(e) => error(self.hwnd, &e),
                }
            }
            _ => {}
        }
    }

    fn thread_msg(&mut self, msg: u32, wp: usize, lp: isize) {
        if msg == WM_JOB_PROGRESS {
            progress_set(self.bar, wp);
        } else if msg == WM_JOB_DONE {
            self.finish(lp);
        }
    }

    fn drop_files(&mut self, files: Vec<PathBuf>) {
        if let Some(p) = files.first() {
            self.open_path(p);
        }
    }
}
