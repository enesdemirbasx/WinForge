//! The `video` command line job: flags to `VideoOps` and the progress-reporting run.
use crate::cli::{Flags, parse, parse_nums};
use crate::cli_ops::{CANCEL, arm_cancel};
use crate::{engine, jobs, video};
use std::path::{Path, PathBuf};

/// Video operations from the `video` command flags.
pub fn video_ops(f: &Flags) -> Result<video::VideoOps, String> {
    let mut ops = video::VideoOps {
        trim_start: f.num("from")?,
        trim_end: f.num("to")?,
        crop: match f.get("crop") {
            Some(s) => {
                let [w, h, x, y] = parse_nums::<4>(s, "--crop w:h:x:y")?;
                Some((w, h, x, y))
            }
            None => None,
        },
        scale_w: f.uint("scale-w")?,
        scale_h: f.uint("scale-h")?,
        speed: f.num("speed")?,
        rotate: f.int("rotate")?,
        hflip: f.has("hflip"),
        vflip: f.has("vflip"),
        mute: f.has("mute"),
        volume: f.num("volume")?,
        replace_audio: f.path("audio"),
        filter: f.get("filter").map(str::to_string).filter(|s| !s.trim().is_empty()),
        format: f.get("format").unwrap_or("mp4").to_string(),
    };
    if ops.rotate.is_some_and(|d| !matches!(d.rem_euclid(360), 0 | 90 | 180 | 270)) {
        return Err("--rotate must be 0, 90, 180 or 270".into());
    }
    if ops.rotate == Some(0) {
        ops.rotate = None;
    }
    Ok(ops)
}

pub fn video(args: &[String]) -> Result<(), String> {
    let value_flags = &["from", "to", "crop", "scale-w", "scale-h", "speed", "rotate", "volume", "audio", "filter", "format", "out-dir", "out"];
    let f = parse(args, value_flags)?;
    f.only(&["from", "to", "crop", "scale-w", "scale-h", "speed", "rotate", "volume", "audio", "filter", "format", "out-dir", "out", "overwrite", "hflip", "vflip", "mute"])?;
    let input = f.pos.first().ok_or("video needs an input file")?;
    let ops = video_ops(&f)?;
    let out = f.path("out").or_else(|| f.pos.get(1).map(PathBuf::from));
    arm_cancel();
    let input = Path::new(input);
    let mut last = -1i32;
    let mut prog = |frac: f64| {
        let p = (frac.clamp(0.0, 1.0) * 100.0).round() as i32;
        if p != last && (p == 100 || p / 10 != last / 10) {
            last = p;
            print!("\r  {p:3}%");
            let _ = std::io::Write::flush(&mut std::io::stdout());
        }
    };
    let r = engine::apply_video(input, &ops, out.as_deref(), f.path("out-dir").as_deref(), f.has("overwrite"), &CANCEL, &mut prog);
    if r.is_ok() {
        println!();
    }
    match r {
        Ok(out) => {
            let title = input.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            jobs::record("video", true, &title, &out.display().to_string());
            println!("ok: {title} -> {}", out.display());
            Ok(())
        }
        Err(e) if e == "cancelled" => Err("cancelled".into()),
        Err(e) => Err(format!("{}: {e}", input.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_flags_become_ops() {
        let args: Vec<String> = ["in.mp4", "--from", "1.5", "--to", "9", "--crop", "640:480:0:0", "--rotate", "90", "--hflip", "--speed", "2", "--format", "mkv"].iter().map(|s| s.to_string()).collect();
        let f = parse(&args[1..], &["from", "to", "crop", "speed", "rotate", "format"]).unwrap();
        let ops = video_ops(&f).unwrap();
        assert_eq!(ops.trim_start, Some(1.5));
        assert_eq!(ops.trim_end, Some(9.0));
        assert_eq!(ops.crop, Some((640, 480, 0, 0)));
        assert_eq!(ops.rotate, Some(90));
        assert!(ops.hflip);
        assert_eq!(ops.speed, Some(2.0));
        assert_eq!(ops.format, "mkv");
        let bad: Vec<String> = ["in.mp4", "--rotate", "45"].iter().map(|s| s.to_string()).collect();
        let f = parse(&bad[1..], &["rotate"]).unwrap();
        assert!(video_ops(&f).is_err());
    }
}
