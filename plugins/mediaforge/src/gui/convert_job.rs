//! Batch conversion worker: runs on a background thread and reports progress back to the page window.
use super::controls::*;
use super::*;
use crate::m;
use crate::{engine, formats, jobs};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub type Item = (PathBuf, &'static formats::Format);

pub fn run(hwnd: HWND, sel: Vec<Item>, opt: engine::ConvertOpts, cancel: Arc<AtomicBool>) {
    let total = sel.len().max(1);
    let mut ok = 0usize;
    let mut errs: Vec<String> = Vec::new();
    let mut last_dir = String::new();
    for (i, (input, dst)) in sel.into_iter().enumerate() {
        if cancel.load(Ordering::SeqCst) {
            break;
        }
        let base = i as f64 / total as f64;
        let step = 1.0 / total as f64;
        let title = input.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let mut prog = |f: f64| {
            let permille = ((base + f.clamp(0.0, 1.0) * step) * 1000.0) as usize;
            post_progress(hwnd, permille);
        };
        match engine::convert(&input, dst, &opt, &cancel, &mut prog) {
            Ok(out) => {
                ok += 1;
                if let Some(p) = out.parent() {
                    last_dir = p.display().to_string();
                }
                let name = out.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                jobs::record("convert", true, &title, &format!("→ {name}"));
            }
            Err(e) => {
                if cancel.load(Ordering::SeqCst) {
                    break;
                }
                jobs::record("convert", false, &title, &e);
                errs.push(format!("{title}: {e}"));
            }
        }
        post_progress(hwnd, ((i + 1) as f64 / total as f64 * 1000.0) as usize);
    }
    let res = if cancel.load(Ordering::SeqCst) {
        Err("cancelled".to_string())
    } else if errs.is_empty() {
        Ok(format!("{}: {ok} → {last_dir}", m!("Готово", "Done", tr: "Tamamlandı", tw: "完成")))
    } else if ok > 0 {
        Err(format!("{ok} ok, {} failed:\n{}", errs.len(), errs.join("\n")))
    } else {
        Err(errs.join("\n"))
    };
    post_done(hwnd, res);
}
