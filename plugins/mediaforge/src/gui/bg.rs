//! Background removal tab: live preview of the cut-out, click-to-pick seed/color, export to PNG.
use super::controls::*;
use super::*;
use crate::m;
use std::path::PathBuf;

pub(super) const OPEN: usize = 1200;
pub(super) const SAVE: usize = 1201;
pub(super) const RESET: usize = 1202;
const PREVIEW: usize = 1203;
pub(super) const MODE: usize = 1210;
pub(super) const COLOR: usize = 1211;
pub(super) const TOL: usize = 1212;
pub(super) const TOL_L: usize = 1213;
pub(super) const FEATHER: usize = 1214;
pub(super) const FEA_L: usize = 1215;
pub(super) const RAD_T: usize = 1216;
pub(super) const RAD_C: usize = 1217;
pub(super) const FILL: usize = 1218;
pub(super) const BAR: usize = 1220;
const S_MOD: usize = 1230;
const S_TOL: usize = 1231;
const S_FEA: usize = 1232;
const S_COL: usize = 1233;
const S_FILL: usize = 1234;
const S_HINT: usize = 1235;
const S_RAD: usize = 1236;

fn nil() -> HWND {
    std::ptr::null_mut()
}

pub struct BgPage {
    pub(super) hwnd: HWND,
    pub(super) preview: HWND,
    pub(super) bar: HWND,
    pub(super) status: HWND,
    pub(super) img: Option<Loaded>,
    pub(super) seed_norm: Option<(f64, f64)>,
    pub(super) busy: bool,
}

impl BgPage {
    pub fn new() -> Self {
        let n = nil;
        Self { hwnd: n(), preview: n(), bar: n(), status: n(), img: None, seed_norm: None, busy: false }
    }
}

impl Page for BgPage {
    fn create(&mut self, h: HWND) {
        self.hwnd = h;
        let m0 = px(12);
        place(button(h, m!("Открыть...", "Open...", tr: "Aç...", tw: "開啟…"), false, OPEN), m0, m0, px(110), px(28));
        place(button(h, m!("Сохранить PNG", "Save PNG", tr: "PNG kaydet", tw: "儲存 PNG"), true, SAVE), m0 + px(118), m0, px(120), px(28));
        place(button(h, m!("Сброс", "Reset", tr: "Sıfırla", tw: "重設"), false, RESET), m0 + px(246), m0, px(80), px(28));
        self.preview = render::create(h, PREVIEW);
        ctl(h, "STATIC", m!("Режим", "Mode", tr: "Kip", tw: "模式"), 0, 0, S_MOD);
        combo(
            h,
            MODE,
            &[
                m!("Края (авто)", "Corners (auto)", tr: "Köşelerden (otomatik)", tw: "角落（自動）"),
                m!("Точка клика", "Clicked point", tr: "Tıklanan nokta", tw: "點擊的位置"),
                m!("Цветовой ключ", "Color key", tr: "Renk anahtarı", tw: "顏色鍵"),
            ],
        );
        ctl(h, "STATIC", m!("Цвет ключа (RRGGBB)", "Key color (RRGGBB)", tr: "Anahtar renk (RRGGBB)", tw: "鍵值顏色 (RRGGBB)"), 0, 0, S_COL);
        edit(h, "FFFFFF", COLOR);
        ctl(h, "STATIC", m!("Допуск", "Tolerance", tr: "Tolerans", tw: "容差"), 0, 0, S_TOL);
        ctl(h, "STATIC", "32", 0, 0, TOL_L);
        track(h, TOL, 0, 120, 32);
        ctl(h, "STATIC", m!("Смягчение края", "Edge feather", tr: "Kenar yumuşatma", tw: "邊緣羽化"), 0, 0, S_FEA);
        ctl(h, "STATIC", "0", 0, 0, FEA_L);
        track(h, FEATHER, 0, 20, 0);
        ctl(h, "STATIC", m!("Заменить фон на", "Replace background with", tr: "Arka planı şununla değiştir", tw: "將背景取代為"), 0, 0, S_RAD);
        ctl(h, "BUTTON", m!("Прозрачный (PNG)", "Transparent (PNG)", tr: "Şeffaf (PNG)", tw: "透明（PNG）"), WS_TABSTOP | BS_AUTORADIOBUTTON as u32 | WS_GROUP, 0, RAD_T);
        set_checked(at(h, RAD_T), true);
        radio(h, m!("Цвет", "Color", tr: "Renk", tw: "顏色"), RAD_C);
        ctl(h, "STATIC", m!("Цвет заливки", "Fill color", tr: "Dolgu rengi", tw: "填滿顏色"), 0, 0, S_FILL);
        let f = edit(h, "FFFFFF", FILL);
        enable(f, false);
        ctl(
            h,
            "STATIC",
            m!(
                "Кликните по фону для выбора точки или цвета",
                "Click the background to pick a point or color",
                tr: "Nokta veya renk seçmek için arka plana tıklayın",
                tw: "點擊背景以選擇取樣點或顏色"
            ),
            0,
            0,
            S_HINT,
        );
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
        place(self.preview, m, top, (rx - px(12) - m).max(px(120)), (bar_y - px(8) - top).max(px(80)));
        place(self.bar, m, bar_y, (w - 2 * m).max(px(80)), px(16));
        place(self.status, m, status_y, w - 2 * m, px(20));
        let mut y = top;
        ctl_place(self.hwnd, S_MOD, rx, y, pw, px(16));
        ctl_place(self.hwnd, MODE, rx, y + px(17), pw, px(140));
        y += px(44);
        ctl_place(self.hwnd, S_COL, rx, y, pw, px(16));
        ctl_place(self.hwnd, COLOR, rx, y + px(17), px(110), px(22));
        y += px(44);
        ctl_place(self.hwnd, S_TOL, rx, y, pw - px(50), px(16));
        ctl_place(self.hwnd, TOL_L, rx + pw - px(46), y, px(46), px(16));
        ctl_place(self.hwnd, TOL, rx, y + px(16), pw, px(26));
        y += px(46);
        ctl_place(self.hwnd, S_FEA, rx, y, pw - px(50), px(16));
        ctl_place(self.hwnd, FEA_L, rx + pw - px(46), y, px(46), px(16));
        ctl_place(self.hwnd, FEATHER, rx, y + px(16), pw, px(26));
        y += px(50);
        ctl_place(self.hwnd, S_RAD, rx, y, pw, px(16));
        ctl_place(self.hwnd, RAD_T, rx, y + px(17), pw, px(20));
        ctl_place(self.hwnd, RAD_C, rx, y + px(39), px(100), px(20));
        ctl_place(self.hwnd, S_FILL, rx + px(104), y + px(41), px(70), px(16));
        ctl_place(self.hwnd, FILL, rx + px(176), y + px(38), pw - px(176), px(22));
        y += px(68);
        ctl_place(self.hwnd, S_HINT, rx, y, pw, px(32));
    }

    fn command(&mut self, id: usize, code: u16) {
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
            SAVE if clicked => self.export(),
            RESET if clicked => {
                if self.img.is_some() {
                    self.reset_controls();
                    self.refresh();
                    self.show_info();
                }
            }
            RAD_T | RAD_C if clicked => {
                enable(self.ctl_at(FILL), is_checked(self.ctl_at(RAD_C)));
                self.refresh();
            }
            COLOR | FILL if code == EN_CHANGE as u16 => self.refresh(),
            MODE if changed => self.refresh(),
            _ => {}
        }
    }

    fn hscroll(&mut self, id: i32, code: u32, _pos: i32) {
        let pair = if id == TOL as i32 {
            Some((TOL, TOL_L))
        } else if id == FEATHER as i32 {
            Some((FEATHER, FEA_L))
        } else {
            None
        };
        let Some((track, lbl)) = pair else { return };
        let v = track_pos(self.ctl_at(track));
        set_text(self.ctl_at(lbl), &v.to_string());
        if code != SB_THUMBTRACK as u32 {
            self.refresh();
        }
    }

    fn preview_event(&mut self, ev: usize, x: i32, y: i32) {
        if ev != EV_UP || x < 0 || y < 0 {
            return;
        }
        let Some(img) = self.img.as_ref() else { return };
        let (sw, sh) = (img.small.width(), img.small.height());
        if sw == 0 || sh == 0 {
            return;
        }
        let (px_, py_) = ((x as u32).min(sw - 1), (y as u32).min(sh - 1));
        let norm = ((px_ as f64 + 0.5) / sw as f64, (py_ as f64 + 0.5) / sh as f64);
        let mode = combo_sel(self.ctl_at(MODE)).unwrap_or(0);
        match mode {
            0 => {
                combo_set(self.ctl_at(MODE), 1);
                self.seed_norm = Some(norm);
            }
            1 => self.seed_norm = Some(norm),
            _ => {
                let rgba = img.small.to_rgba8();
                let p = rgba.get_pixel(px_, py_);
                set_text(self.ctl_at(COLOR), &format!("{:02X}{:02X}{:02X}", p[0], p[1], p[2]));
            }
        }
        self.refresh();
    }

    fn thread_msg(&mut self, msg: u32, wp: usize, lp: isize) {
        if msg == WM_JOB_PROGRESS {
            progress_set(self.bar, wp);
        } else if msg == WM_JOB_DONE {
            self.busy = false;
            enable(self.ctl_at(SAVE), true);
            progress_set(self.bar, 0);
            match take_done(lp) {
                Ok(s) => set_text(self.status, &s),
                Err(e) if e == "cancelled" => set_text(self.status, m!("Отменено", "Cancelled", tr: "İptal edildi", tw: "已取消")),
                Err(e) => {
                    set_text(self.status, m!("Ошибка", "Failed", tr: "Başarısız", tw: "失敗"));
                    error(self.hwnd, &e);
                }
            }
        }
    }

    fn drop_files(&mut self, files: Vec<PathBuf>) {
        if let Some(p) = files.first() {
            self.open_path(p);
        }
    }
}

fn ctl_place(parent: HWND, id: usize, x: i32, y: i32, cx: i32, cy: i32) {
    place(at(parent, id), x, y, cx.max(0), cy.max(0));
}
