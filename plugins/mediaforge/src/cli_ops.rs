//! The job commands behind the command line (`convert`, `image`, `bg`, `video`, `info`).
use crate::cli::{Flags, parse, parse_color, parse_nums};
use crate::{bg, engine, ffmpeg, font, formats, imageconv, jobs, photo};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) static CANCEL: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn on_ctrl(_kind: u32) -> i32 {
    CANCEL.store(true, Ordering::SeqCst);
    1
}

pub(crate) fn arm_cancel() {
    CANCEL.store(false, Ordering::SeqCst);
    unsafe {
        windows_sys::Win32::System::Console::SetConsoleCtrlHandler(Some(on_ctrl), 1);
    }
}

fn finish(kind: &str, input: &Path, r: Result<PathBuf, String>) -> bool {
    let title = input.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| input.display().to_string());
    match r {
        Ok(out) => {
            jobs::record(kind, true, &title, &out.display().to_string());
            println!("ok: {title} -> {}", out.display());
            true
        }
        Err(e) => {
            jobs::record(kind, false, &title, &e);
            eprintln!("error: {title}: {e}");
            false
        }
    }
}

fn tally(ok: usize, total: usize) -> Result<(), String> {
    if ok == total {
        Ok(())
    } else {
        Err(format!("{} of {total} job(s) failed", total - ok))
    }
}

pub fn convert(args: &[String], ico_only: bool) -> Result<(), String> {
    let f = parse(args, &["to", "out-dir", "quality", "enc", "bg"])?;
    f.only(&["to", "out-dir", "quality", "enc", "bg", "overwrite"])?;
    let to = match (ico_only, f.get("to")) {
        (true, None) => "ico",
        (_, Some(t)) => t,
        _ => return Err("--to <format> is required (see `mediaforge formats`)".into()),
    };
    let dst = formats::find(to).ok_or_else(|| format!("unknown format: {to} (see `mediaforge formats`)"))?;
    if f.pos.is_empty() {
        return Err("no input files given".into());
    }
    let opt = engine::ConvertOpts {
        out_dir: f.path("out-dir"),
        overwrite: f.has("overwrite"),
        quality: f.uint("quality")?.map(|q| q.clamp(1, 100) as u8).unwrap_or(92),
        bg: f.get("bg").map(parse_color).transpose()?.unwrap_or([255, 255, 255]),
        enc: f.get("enc").unwrap_or("utf8").to_string(),
    };
    arm_cancel();
    let mut ok = 0;
    for p in &f.pos {
        let mut prog = |_: f64| {};
        if finish("convert", Path::new(p), engine::convert(Path::new(p), dst, &opt, &CANCEL, &mut prog)) {
            ok += 1;
        }
    }
    tally(ok, f.pos.len())
}

fn image_flags() -> &'static [&'static str] {
    &[
        "to", "out", "out-dir", "quality", "bg", "rotate", "crop", "resize", "fit", "brightness", "contrast", "saturation", "preset", "blur", "sharpen", "watermark", "wm-corner",
        "wm-scale", "wm-opacity", "wm-margin", "mode", "seed", "color", "tolerance", "feather", "fill",
    ]
}

fn corner_of(s: &str) -> Result<font::Corner, String> {
    Ok(match s.to_ascii_lowercase().as_str() {
        "tl" | "top-left" | "topleft" => font::Corner::TopLeft,
        "tr" | "top-right" | "topright" => font::Corner::TopRight,
        "bl" | "bottom-left" | "bottomleft" => font::Corner::BottomLeft,
        "br" | "bottom-right" | "bottomright" => font::Corner::BottomRight,
        "center" | "c" | "middle" => font::Corner::Center,
        other => return Err(format!("unknown corner: {other} (tl, tr, bl, br, center)")),
    })
}

/// Shared background options from `--mode/--seed/--color/--tolerance/--feather/--fill`.
pub fn bg_options(f: &Flags) -> Result<bg::Options, String> {
    let color = f.get("color").map(parse_color).transpose()?;
    let mode = match f.get("mode").unwrap_or("").to_ascii_lowercase().as_str() {
        "" | "corners" | "corner" => {
            if let Some(c) = color { bg::Mode::Color(c) } else { bg::Mode::Corners }
        }
        "seed" | "point" | "click" => {
            let s = f.get("seed").ok_or("--mode seed needs --seed x,y")?;
            let [x, y] = parse_nums::<2>(s, "--seed")?;
            bg::Mode::Seed { x, y }
        }
        "color" | "colour" | "key" => bg::Mode::Color(color.ok_or("--mode color needs --color RRGGBB")?),
        other => return Err(format!("unknown mode: {other} (corners, seed, color)")),
    };
    let target = match f.get("fill").map(|s| s.to_ascii_lowercase()) {
        None => bg::Target::Transparent,
        Some(s) if s == "transparent" || s == "none" => bg::Target::Transparent,
        Some(_) => bg::Target::Color(parse_color(f.get("fill").unwrap())?),
    };
    let tolerance = f.uint("tolerance")?.map(|t| t.min(255) as u8).unwrap_or(32);
    let feather = f.uint("feather")?.unwrap_or(0);
    Ok(bg::Options { mode, tolerance, feather, target })
}

/// Photo operations from the `image` command flags.
pub fn photo_ops(f: &Flags) -> Result<engine::PhotoOps, String> {
    let adjust = photo::Adjust {
        brightness: f.int("brightness")?.unwrap_or(0).clamp(-100, 100),
        contrast: f.int("contrast")?.unwrap_or(0).clamp(-100, 100),
        saturation: f.int("saturation")?.unwrap_or(0).clamp(-100, 100),
    };
    let rotate = f.int("rotate")?.unwrap_or(0);
    if !matches!(rotate.rem_euclid(360), 0 | 90 | 180 | 270) {
        return Err(format!("--rotate must be 0, 90, 180 or 270, got {rotate}"));
    }
    let crop = match f.get("crop") {
        Some(s) => {
            let [a, b, c, d] = parse_nums::<4>(s, "--crop x,y,w,h")?;
            Some((a, b, c, d))
        }
        None => None,
    };
    let resize = match f.get("resize") {
        Some(s) => {
            let [w, h] = parse_nums::<2>(s, "--resize WxH")?;
            Some((w, h))
        }
        None => None,
    };
    let fit = f.get("fit").map(fit_pair).transpose()?;
    let watermark = match f.get("watermark") {
        None => None,
        Some("") => None,
        Some(t) => Some(engine::Watermark {
            text: t.to_string(),
            corner: corner_of(f.get("wm-corner").unwrap_or("br"))?,
            scale: f.uint("wm-scale")?.unwrap_or(2).clamp(1, 12),
            opacity: f.uint("wm-opacity")?.map(|o| o.min(255) as u8).unwrap_or(200),
            margin: f.int("wm-margin")?.unwrap_or(8),
        }),
    };
    Ok(engine::PhotoOps {
        rotate,
        flip_h: f.has("flip-h"),
        flip_v: f.has("flip-v"),
        crop,
        fit,
        resize,
        adjust,
        preset: f.get("preset").unwrap_or("").to_string(),
        blur: f.num("blur")?.map(|v| v as f32),
        sharpen: f.num("sharpen")?.map(|v| v as f32),
        watermark,
        remove_bg: if f.has("remove-bg") { Some(bg_options(f)?) } else { None },
    })
}

fn fit_pair(s: &str) -> Result<(Option<u32>, Option<u32>), String> {
    let s = s.trim().to_ascii_lowercase();
    let (a, b) = s.split_once('x').ok_or_else(|| format!("--fit expects WxH, got {s:?}"))?;
    let one = |v: &str| -> Result<Option<u32>, String> {
        if v.is_empty() || v == "0" || v == "*" { Ok(None) } else { v.parse::<u32>().map(Some).map_err(|_| format!("--fit: {v:?} is not a number")) }
    };
    let (w, h) = (one(a)?, one(b)?);
    if w.is_none() && h.is_none() {
        return Err("--fit needs at least one dimension (e.g. 1200x or x900)".into());
    }
    Ok((w, h))
}

pub fn image(args: &[String]) -> Result<(), String> {
    let f = parse(args, image_flags())?;
    f.only(&["to", "out", "out-dir", "quality", "bg", "rotate", "crop", "resize", "fit", "brightness", "contrast", "saturation", "preset", "blur", "sharpen", "watermark", "wm-corner", "wm-scale", "wm-opacity", "wm-margin", "mode", "seed", "color", "tolerance", "feather", "fill", "overwrite", "flip-h", "flip-v", "remove-bg"])?;
    let input = f.pos.first().ok_or("image needs an input file")?;
    let dst = formats::find(f.get("to").unwrap_or("png")).ok_or_else(|| format!("unknown format: {}", f.get("to").unwrap_or("png")))?;
    let ops = photo_ops(&f)?;
    let quality = f.uint("quality")?.map(|q| q.clamp(1, 100) as u8).unwrap_or(92);
    let bgc = f.get("bg").map(parse_color).transpose()?.unwrap_or([255, 255, 255]);
    let over = f.has("overwrite");
    let input = Path::new(input);
    let r = match f.path("out") {
        Some(out) => {
            if !over && out.exists() {
                Err(format!("output already exists: {} (use --overwrite)", out.display()))
            } else {
                imageconv::load(input).and_then(|img| engine::photo_apply(&img, &ops)).and_then(|img| engine::save_image_to(&img, &out, dst, quality, bgc, over))
            }
        }
        None => engine::apply_photo(input, &ops, dst, quality, bgc, f.path("out-dir").as_deref(), over),
    };
    if finish("image", input, r) { Ok(()) } else { tally(0, 1) }
}

pub fn bg(args: &[String]) -> Result<(), String> {
    let f = parse(args, &["out", "out-dir", "mode", "seed", "color", "tolerance", "feather", "fill"])?;
    f.only(&["out", "out-dir", "mode", "seed", "color", "tolerance", "feather", "fill", "overwrite"])?;
    let input = f.pos.first().ok_or("bg needs an input image")?;
    let opt = bg_options(&f)?;
    let over = f.has("overwrite");
    let input = Path::new(input);
    let r = match f.path("out") {
        Some(out) => engine::apply_bg_to(input, &opt, &out, over),
        None => engine::apply_bg(input, &opt, f.path("out-dir").as_deref(), over),
    };
    if finish("bg", input, r) { Ok(()) } else { tally(0, 1) }
}

pub fn info(args: &[String]) -> Result<(), String> {
    if args.is_empty() {
        return Err("info needs at least one file".into());
    }
    for a in args {
        let p = Path::new(a);
        if !p.is_file() {
            println!("{a}: not found");
            continue;
        }
        let size = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
        let kind = formats::kind_of(p);
        let ext = formats::ext_of(p);
        println!("{}  ({size} bytes, {})", p.display(), kind.label());
        match kind {
            formats::Kind::Image if !matches!(ext.as_str(), "gif" | "apng" | "avif" | "tiff" | "tif" | "exr" | "qoi") => {
                match imageconv::load(p) {
                    Ok(img) => println!("  {} x {}  {}", img.width(), img.height(), ext.to_ascii_uppercase()),
                    Err(e) => println!("  cannot read: {e}"),
                }
            }
            _ => match ffmpeg::probe(p) {
                Ok(i) => {
                    println!("  {} x {}  {}", i.width, i.height, ffmpeg::fmt_duration(i.duration));
                    println!("  video: {}  audio: {}  fps: {:.2}  bitrate: {} kbps", empty(&i.video), empty(&i.audio), i.fps, i.bitrate / 1000);
                }
                Err(e) => println!("  probe failed: {e}"),
            },
        }
    }
    Ok(())
}

fn empty(s: &str) -> &str {
    if s.is_empty() { "-" } else { s }
}
