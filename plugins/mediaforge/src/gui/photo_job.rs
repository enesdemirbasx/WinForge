//! Photo editor worker: applies the full-resolution edit stack on a background thread.
use super::*;
use crate::m;
use crate::{engine, formats, jobs};
use image::DynamicImage;
use std::path::PathBuf;

pub fn save(hwnd: HWND, img: DynamicImage, path: PathBuf, ops: engine::PhotoOps, dst: &'static formats::Format, quality: u8, bg: [u8; 3]) {
    let title = path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    post_progress(hwnd, 100);
    let res = match engine::apply_photo_image(&img, &path, &ops, dst, quality, bg, None, false) {
        Ok(out) => {
            let name = out.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            jobs::record("photo", true, &title, &format!("→ {name}"));
            Ok(format!("{}: {}", m!("Сохранено", "Saved", tr: "Kaydedildi", tw: "已儲存"), out.display()))
        }
        Err(e) => {
            jobs::record("photo", false, &title, &e);
            Err(format!("{title}: {e}"))
        }
    };
    post_done(hwnd, res);
}
