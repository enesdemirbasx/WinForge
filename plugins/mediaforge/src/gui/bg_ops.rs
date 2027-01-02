//! Background removal logic: options from controls, live cut-out preview, open and export.
use super::bg::*;
use super::bg_job;
use super::controls::*;
use super::*;
use crate::bg::{self, Mode, Options, Target};
use crate::m;
use crate::cli;
use image::DynamicImage;
use std::path::Path;
use std::thread;

impl BgPage {
    pub(super) fn ctl_at(&self, id: usize) -> HWND {
        at(self.hwnd, id)
    }

    pub(super) fn options(&self, w: u32, h: u32, strict: bool) -> Result<Options, String> {
        let (w, h) = (w.max(1), h.max(1));
        let mode = match combo_sel(self.ctl_at(MODE)).unwrap_or(0) {
            1 => match self.seed_norm {
                Some((nx, ny)) => Mode::Seed {
                    x: ((nx * w as f64) as u32).min(w - 1),
                    y: ((ny * h as f64) as u32).min(h - 1),
                },
                None if strict => {
                    return Err(m!(
                        "Кликните по фону на изображении.",
                        "Click the background in the image.",
                        tr: "Görüntüde arka plana tıklayın.",
                        tw: "請在圖片中點擊背景。"
                    )
                    .into());
                }
                None => Mode::Seed { x: 0, y: 0 },
            },
            2 => match cli::parse_color(text(self.ctl_at(COLOR)).trim()) {
                Ok(c) => Mode::Color(c),
                Err(e) if strict => return Err(e),
                Err(_) => Mode::Color([255, 255, 255]),
            },
            _ => Mode::Corners,
        };
        let target = if is_checked(self.ctl_at(RAD_C)) {
            Target::Color(cli::parse_color(text(self.ctl_at(FILL)).trim())?)
        } else {
            Target::Transparent
        };
        Ok(Options {
            mode,
            tolerance: track_pos(self.ctl_at(TOL)).clamp(0, 255) as u8,
            feather: track_pos(self.ctl_at(FEATHER)).max(0) as u32,
            target,
        })
    }

    pub(super) fn refresh(&mut self) {
        let Some(img) = self.img.as_ref() else {
            render::clear(self.preview);
            return;
        };
        let rgba = img.small.to_rgba8();
        let (w, h) = rgba.dimensions();
        let opts = match self.options(w, h, false) {
            Ok(o) => o,
            Err(e) => {
                set_text(self.status, &e);
                return;
            }
        };
        let out = bg::remove_bg(&rgba, &opts);
        render::set_image(self.preview, &DynamicImage::ImageRgba8(out));
    }

    pub(super) fn sync_labels(&self) {
        set_text(self.ctl_at(TOL_L), &track_pos(self.ctl_at(TOL)).to_string());
        set_text(self.ctl_at(FEA_L), &track_pos(self.ctl_at(FEATHER)).to_string());
    }

    pub(super) fn reset_controls(&mut self) {
        combo_set(self.ctl_at(MODE), 0);
        set_text(self.ctl_at(COLOR), "FFFFFF");
        track_set(self.ctl_at(TOL), 0, 120, 32);
        track_set(self.ctl_at(FEATHER), 0, 20, 0);
        set_checked(self.ctl_at(RAD_T), true);
        set_checked(self.ctl_at(RAD_C), false);
        set_text(self.ctl_at(FILL), "FFFFFF");
        enable(self.ctl_at(FILL), false);
        self.seed_norm = None;
        self.sync_labels();
    }

    pub(super) fn show_info(&mut self) {
        let Some(img) = self.img.as_ref() else { return };
        let (w, h) = img.dims();
        let name = img.path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        set_text(self.status, &format!("{name} — {w} × {h}"));
    }

    pub(super) fn open_path(&mut self, p: &Path) {
        match Loaded::open(p) {
            Ok(l) => {
                self.img = Some(l);
                self.reset_controls();
                if let Some(img) = self.img.as_ref() {
                    render::set_image(self.preview, &img.small);
                }
                self.refresh();
                self.show_info();
            }
            Err(e) => {
                set_text(self.status, m!("Ошибка", "Failed", tr: "Başarısız", tw: "失敗"));
                error(self.hwnd, &e);
            }
        }
    }

    pub(super) fn export(&mut self) {
        if self.busy {
            return;
        }
        let Some(img) = self.img.as_ref() else {
            error(self.hwnd, m!("Сначала откройте изображение.", "Open an image first.", tr: "Önce bir görüntü açın.", tw: "請先開啟圖片。"));
            return;
        };
        let (w, h) = img.dims();
        let opt = match self.options(w, h, true) {
            Ok(o) => o,
            Err(e) => {
                error(self.hwnd, &e);
                return;
            }
        };
        let path = img.path.clone();
        self.busy = true;
        enable(self.ctl_at(SAVE), false);
        set_text(self.status, m!("Удаление фона…", "Removing background...", tr: "Arka plan siliniyor...", tw: "正在移除背景…"));
        let hwnd_i = self.hwnd as isize;
        thread::spawn(move || bg_job::run(hwnd_i as HWND, path, opt));
    }
}
