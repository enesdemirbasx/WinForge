//! Photo editor logic: building the edit stack from the controls, live preview and export.
use super::photo::*;
use super::photo_job;
use super::*;
use crate::m;
use crate::photo as ph;
use crate::{cli, engine, font};
use std::thread;

impl PhotoPage {
    pub(super) fn h(&self, id: usize) -> HWND {
        at(self.hwnd, id)
    }

    pub(super) fn corner(&self) -> font::Corner {
        match combo_sel(self.h(CORNER)).unwrap_or(0) {
            1 => font::Corner::TopRight,
            2 => font::Corner::BottomLeft,
            3 => font::Corner::BottomRight,
            4 => font::Corner::Center,
            _ => font::Corner::TopLeft,
        }
    }

    pub(super) fn ops(&self, w: u32, h: u32) -> engine::PhotoOps {
        let b = track_pos(self.h(BR));
        let c = track_pos(self.h(CO));
        let s = track_pos(self.h(SA));
        let bl = track_pos(self.h(BL));
        let sh = track_pos(self.h(SH));
        let pre = combo_sel(self.h(PRESET)).and_then(|i| PRESETS.get(i)).copied().unwrap_or("none");
        let wm_text = text(self.h(WM));
        let m = w.min(h);
        let watermark = (!wm_text.trim().is_empty()).then(|| engine::Watermark {
            text: wm_text,
            corner: self.corner(),
            scale: ((m * 5 / 100) / 7).clamp(1, 64),
            opacity: track_pos(self.h(OP)).clamp(0, 255) as u8,
            margin: ((m as f32 * 0.02) as i32).max(2),
        });
        engine::PhotoOps {
            adjust: ph::Adjust { brightness: b, contrast: c, saturation: s },
            preset: pre.to_string(),
            blur: (bl > 0).then_some(bl as f32 / 10.0),
            sharpen: (sh > 0).then_some(sh as f32),
            watermark,
            ..Default::default()
        }
    }

    pub(super) fn refresh(&mut self) {
        let Some(img) = self.img.as_ref() else {
            render::clear(self.preview);
            return;
        };
        let (w, h) = (img.small.width(), img.small.height());
        let ops = self.ops(w, h);
        match engine::photo_apply(&img.small, &ops) {
            Ok(out) => render::set_image(self.preview, &out),
            Err(e) => set_text(self.status, &e),
        }
    }

    pub(super) fn reset_controls(&mut self) {
        for (id, min, max, pos) in [(BR, -100, 100, 0), (CO, -100, 100, 0), (SA, -100, 100, 0), (BL, 0, 50, 0), (SH, 0, 100, 0), (OP, 0, 255, 200)] {
            track_set(self.h(id), min, max, pos);
        }
        for (lbl, track) in [(L_BR, BR), (L_CO, CO), (L_SA, SA), (L_BL, BL), (L_SH, SH), (L_OP, OP)] {
            let v = track_pos(self.h(track));
            set_text(self.h(lbl), &v.to_string());
        }
        combo_set(self.h(PRESET), 0);
        combo_set(self.h(CORNER), CORNERS.iter().position(|c| *c == "br").unwrap_or(0));
        set_text(self.h(WM), "");
    }

    pub(super) fn open_path(&mut self, p: &std::path::Path) {
        match Loaded::open(p) {
            Ok(l) => {
                self.img = Some(l);
                self.sel_start = None;
                self.sel = None;
                self.dragging = false;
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

    pub(super) fn show_info(&mut self) {
        let Some(img) = self.img.as_ref() else { return };
        let (w, h) = img.dims();
        let name = img.path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        set_text(self.status, &format!("{name} — {w} × {h}"));
    }

    pub(super) fn save_now(&mut self) {
        if self.busy {
            return;
        }
        if self.img.is_none() {
            error(self.hwnd, m!("Сначала откройте изображение.", "Open an image first.", tr: "Önce bir görüntü açın.", tw: "請先開啟圖片。"));
            return;
        }
        let fmts = rust_fmts();
        let Some(dst) = combo_sel(self.h(FMT)).and_then(|i| fmts.get(i)).copied() else { return };
        let bg = match cli::parse_color(text(self.h(BGE)).trim()) {
            Ok(c) => c,
            Err(e) => {
                error(self.hwnd, &e);
                return;
            }
        };
        let quality = text(self.h(QUAL)).trim().parse::<u8>().unwrap_or(92).clamp(1, 100);
        let Some(img) = self.img.as_ref() else { return };
        let (w, h) = img.dims();
        let ops = self.ops(w, h);
        // Rotate, flip and crop act on `img.full` in place, so export the pixels we hold instead of re-reading the file.
        let full = img.full.clone();
        let path = img.path.clone();
        self.busy = true;
        enable(self.h(SAVE), false);
        set_text(self.status, m!("Сохранение…", "Saving...", tr: "Kaydediliyor...", tw: "儲存中…"));
        let hwnd_i = self.hwnd as isize;
        thread::spawn(move || photo_job::save(hwnd_i as HWND, full, path, ops, dst, quality, bg));
    }

    pub(super) fn finish(&mut self, lp: isize) {
        self.busy = false;
        enable(self.h(SAVE), true);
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
