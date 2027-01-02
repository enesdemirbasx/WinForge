//! Video/audio worker: drives ffmpeg on a background thread and reports progress to the page.
use super::*;
use crate::m;
use crate::video::VideoOps;
use crate::{engine, jobs};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub fn run(hwnd: HWND, path: PathBuf, ops: VideoOps, cancel: Arc<AtomicBool>) {
    let title = path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let mut prog = |f: f64| post_progress(hwnd, (f.clamp(0.0, 1.0) * 1000.0) as usize);
    let res = match engine::apply_video(&path, &ops, None, None, false, &cancel, &mut prog) {
        Ok(out) => {
            let name = out.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            jobs::record("video", true, &title, &format!("→ {name}"));
            Ok(format!("{}: {}", m!("Сохранено", "Saved", tr: "Kaydedildi", tw: "已儲存"), out.display()))
        }
        Err(e) if cancel.load(Ordering::SeqCst) || e == "cancelled" => {
            jobs::record("video", false, &title, m!("Отменено", "Cancelled", tr: "İptal edildi", tw: "已取消"));
            Err("cancelled".into())
        }
        Err(e) => {
            jobs::record("video", false, &title, &e);
            Err(format!("{title}: {e}"))
        }
    };
    post_done(hwnd, res);
}
