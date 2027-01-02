//! Background-removal worker: runs the cut-out on the full-resolution image.
use super::*;
use crate::bg;
use crate::m;
use crate::{engine, jobs};
use std::path::PathBuf;

pub fn run(hwnd: HWND, path: PathBuf, opt: bg::Options) {
    let title = path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    post_progress(hwnd, 100);
    let res = match engine::apply_bg(&path, &opt, None, false) {
        Ok(out) => {
            let name = out.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            jobs::record("bg", true, &title, &format!("→ {name}"));
            Ok(format!("{}: {}", m!("Сохранено", "Saved", tr: "Kaydedildi", tw: "已儲存"), out.display()))
        }
        Err(e) => {
            jobs::record("bg", false, &title, &e);
            Err(format!("{title}: {e}"))
        }
    };
    post_done(hwnd, res);
}
