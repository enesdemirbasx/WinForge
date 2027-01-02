//! Command line front end. With no arguments the window opens instead (`main.rs` handles that).
use crate::{cli_ops, cli_video, formats, jobs};

pub struct Flags {
    pub pos: Vec<String>,
    flags: Vec<(String, String)>,
}

impl Flags {
    pub fn get(&self, k: &str) -> Option<&str> {
        self.flags.iter().rev().find(|(n, _)| n == k).map(|(_, v)| v.as_str())
    }
    pub fn has(&self, k: &str) -> bool {
        self.get(k).is_some()
    }
    pub fn path(&self, k: &str) -> Option<std::path::PathBuf> {
        self.get(k).map(std::path::PathBuf::from)
    }
    pub fn num(&self, k: &str) -> Result<Option<f64>, String> {
        match self.get(k) {
            None => Ok(None),
            Some(v) => v.parse::<f64>().map(Some).map_err(|_| format!("--{k} expects a number, got {v:?}")),
        }
    }
    pub fn int(&self, k: &str) -> Result<Option<i32>, String> {
        match self.get(k) {
            None => Ok(None),
            Some(v) => v.parse::<i32>().map(Some).map_err(|_| format!("--{k} expects a whole number, got {v:?}")),
        }
    }
    pub fn uint(&self, k: &str) -> Result<Option<u32>, String> {
        match self.get(k) {
            None => Ok(None),
            Some(v) => v.parse::<u32>().map(Some).map_err(|_| format!("--{k} expects a whole number, got {v:?}")),
        }
    }
    /// Rejects any flag not listed in `allowed` (typo protection).
    pub fn only(&self, allowed: &[&str]) -> Result<(), String> {
        for (n, _) in &self.flags {
            if !allowed.contains(&n.as_str()) {
                return Err(format!("unknown option: --{n}"));
            }
        }
        Ok(())
    }
}

/// `--name value`, `--name=value` and switch flags (`--overwrite`). Anything else is positional.
pub fn parse(args: &[String], value_flags: &[&str]) -> Result<Flags, String> {
    let mut pos = Vec::new();
    let mut flags = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if let Some(body) = a.strip_prefix("--") {
            let (name, inline) = match body.split_once('=') {
                Some((n, v)) => (n, Some(v.to_string())),
                None => (body, None),
            };
            if value_flags.contains(&name) {
                let v = match inline {
                    Some(v) => v,
                    None => {
                        i += 1;
                        args.get(i).cloned().ok_or_else(|| format!("--{name} needs a value"))?
                    }
                };
                flags.push((name.to_string(), v));
            } else if inline.is_some() {
                return Err(format!("--{name} does not take a value"));
            } else {
                flags.push((name.to_string(), "1".into()));
            }
        } else {
            pos.push(a.clone());
        }
        i += 1;
    }
    Ok(Flags { pos, flags })
}

/// `RRGGBB` or `#RRGGBB`.
pub fn parse_color(s: &str) -> Result<[u8; 3], String> {
    let h = s.trim().trim_start_matches('#');
    if h.len() != 6 || !h.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!("colour must be RRGGBB, got {s:?}"));
    }
    let b = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).map_err(|e| e.to_string());
    Ok([b(0)?, b(2)?, b(4)?])
}

/// Splits `sep`-separated (or `x`/`:` separated) numbers, e.g. `800x600` or `10,20,30,40`.
pub fn parse_nums<const N: usize>(s: &str, what: &str) -> Result<[u32; N], String> {
    let parts: Vec<&str> = s.split([',', 'x', 'X', ':', ' ']).filter(|p| !p.is_empty()).collect();
    if parts.len() != N {
        return Err(format!("{what} expects {N} numbers, got {s:?}"));
    }
    let mut out = [0u32; N];
    for (i, p) in parts.iter().enumerate() {
        out[i] = p.parse::<u32>().map_err(|_| format!("{what}: {p:?} is not a whole number"))?;
    }
    Ok(out)
}

pub fn help_text() -> String {
    [
        "MediaForge - convert files, edit photos and video, remove backgrounds",
        "",
        "usage: mediaforge <command> [options]    (run without arguments for the window)",
        "",
        "  formats                                  list every output format",
        "  convert <file>... --to <fmt> [--out-dir DIR] [--overwrite] [--quality 1-100]",
        "          [--enc utf8|utf8bom|utf16le|utf16be|cp1252] [--bg RRGGBB]",
        "  image <file> [--to <fmt>] [--out FILE] [--out-dir DIR] [--overwrite] [--quality N] [--bg RRGGBB]",
        "          [--rotate 90|180|270] [--flip-h] [--flip-v] [--crop x,y,w,h] [--resize WxH] [--fit WxH]",
        "          [--brightness N] [--contrast N] [--saturation N] [--preset none|grayscale|sepia|invert|warm|cool|vintage|auto]",
        "          [--blur SIGMA] [--sharpen N] [--watermark TEXT] [--wm-corner tl|tr|bl|br|center]",
        "          [--wm-scale N] [--wm-opacity N] [--wm-margin N] [--remove-bg]",
        "  bg <file> [--out FILE] [--out-dir DIR] [--overwrite] [--mode corners|color|seed] [--seed x,y]",
        "          [--color RRGGBB] [--tolerance N] [--feather N] [--fill transparent|RRGGBB]",
        "  video <file> [output] [--from SEC] [--to SEC] [--crop w:h:x:y] [--scale-w N] [--scale-h N]",
        "          [--speed X] [--rotate 90|180|270] [--hflip] [--vflip] [--mute] [--volume X]",
        "          [--audio FILE] [--filter EXPR] [--format <fmt>] [--out-dir DIR] [--overwrite]",
        "  ico <file>... [--out-dir DIR] [--overwrite]     make a multi-size .ico (16..256 px)",
        "  info <file>...                           show size, dimensions, duration, codecs",
        "  history [clear]                          recent jobs kept by MediaForge",
        "  help                                     this text",
    ]
    .join("\r\n")
}

/// Explorer's right-click verbs run without a console: report a failure in a message box instead of stderr.
fn alert(e: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MB_SETFOREGROUND, MB_TOPMOST, MessageBoxW};
    let text: Vec<u16> = format!("{e}\0").encode_utf16().collect();
    let title: Vec<u16> = "WinForge Media Studio\0".encode_utf16().collect();
    unsafe {
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONERROR | MB_TOPMOST | MB_SETFOREGROUND);
    }
}

pub fn run(args: Vec<String>) -> i32 {
    let alert_errors = args.iter().skip(1).any(|a| a.eq_ignore_ascii_case("--alert"));
    let args: Vec<String> = args.into_iter().filter(|a| !a.eq_ignore_ascii_case("--alert")).collect();
    let cmd = args.get(1).map(|s| s.to_ascii_lowercase());
    let rest: Vec<String> = args.iter().skip(2).cloned().collect();
    let r = match cmd.as_deref() {
        None | Some("help") | Some("--help") | Some("-h") | Some("/?") => {
            print!("{}", help_text());
            Ok(())
        }
        Some("formats") => cmd_formats(),
        Some("convert") => cli_ops::convert(&rest, false),
        Some("ico") => cli_ops::convert(&rest, true),
        Some("image") => cli_ops::image(&rest),
        Some("bg") => cli_ops::bg(&rest),
        Some("video") => cli_video::video(&rest),
        Some("info") => cli_ops::info(&rest),
        Some("history") => cmd_history(&rest),
        Some(other) => Err(format!("unknown command: {other} (try `mediaforge help`)")),
    };
    match r {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("error: {e}");
            if alert_errors {
                alert(&e);
            }
            1
        }
    }
}

fn cmd_formats() -> Result<(), String> {
    println!("id       ext      kind   backend    description");
    for x in formats::FORMATS {
        let backend = match x.backend {
            formats::Backend::RustImage => "built-in",
            formats::Backend::Ffmpeg => "ffmpeg",
            formats::Backend::Text => "text",
        };
        println!("{:<8} {:<8} {:<6} {:<10} {}", x.id, x.ext, x.kind.label(), backend, x.label);
    }
    println!("{} formats", formats::FORMATS.len());
    Ok(())
}

fn cmd_history(rest: &[String]) -> Result<(), String> {
    if rest.first().map(|s| s.eq_ignore_ascii_case("clear")).unwrap_or(false) {
        jobs::clear();
        println!("history cleared");
        return Ok(());
    }
    let list = jobs::load();
    if list.is_empty() {
        println!("no jobs recorded yet");
    }
    for e in list {
        println!("{}  {:<4} {:<8} {} -> {}", e.time, if e.ok { "ok" } else { "FAIL" }, e.kind, e.title, e.note);
    }
    Ok(())
}
