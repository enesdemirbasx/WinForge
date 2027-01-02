//! Locating and driving ffmpeg/ffprobe: capture, progress with cancel, image decoding and probing.
use crate::json::{self, Json};
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn env_dir(key: &str) -> Option<PathBuf> {
    std::env::var_os(key).map(PathBuf::from).filter(|p| !p.as_os_str().is_empty())
}

/// Directories searched for `ffmpeg.exe` / `ffprobe.exe`, in priority order.
pub fn search_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(env) = env_dir("WINFORGE_FFMPEG") {
        if env.is_dir() {
            v.push(env);
        } else if let Some(parent) = env.parent() {
            v.push(parent.to_path_buf());
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            v.push(dir.to_path_buf());
            if let Some(parent) = dir.parent() {
                v.push(parent.to_path_buf());
                v.push(parent.join("mediaforge"));
            }
        }
    }
    if let Some(pf) = env_dir("ProgramFiles") {
        v.push(pf.join("WinForge").join("mediaforge"));
        v.push(pf.join("WinForge"));
    }
    if let Some(la) = env_dir("LOCALAPPDATA") {
        v.push(la.join("WinForge").join("ffmpeg"));
        v.push(la.join("WinForge").join("ffmpeg").join("bin"));
    }
    if let Some(up) = env_dir("USERPROFILE") {
        v.push(up.join("tools").join("ffmpeg"));
        v.push(up.join("tools").join("ffmpeg").join("bin"));
        v.push(up.join("scoop").join("shims"));
    }
    if let Some(path) = std::env::var_os("PATH") {
        v.extend(std::env::split_paths(&path));
    }
    if let Some(choco) = env_dir("ChocolateyInstall") {
        v.push(choco.join("bin"));
    }
    v.push(PathBuf::from(r"C:\ProgramData\chocolatey\bin"));
    v
}

/// Finds an ffmpeg tool (`"ffmpeg"` or `"ffprobe"`). An explicit `WINFORGE_FFMPEG` file path wins for `ffmpeg`.
pub fn find_tool(name: &str) -> Option<PathBuf> {
    let file = format!("{name}.exe");
    if name == "ffmpeg"
        && let Some(env) = env_dir("WINFORGE_FFMPEG")
        && env.is_file()
    {
        return Some(env);
    }
    let mut seen = std::collections::HashSet::new();
    for dir in search_dirs() {
        let cand = dir.join(&file);
        if cand.is_file() && seen.insert(cand.clone()) {
            return Some(cand);
        }
    }
    None
}

pub fn ffmpeg() -> Result<PathBuf, String> {
    find_tool("ffmpeg").ok_or_else(|| "ffmpeg was not found. Install it (winget install Gyan.FFmpeg) or set WINFORGE_FFMPEG to ffmpeg.exe.".to_string())
}

pub fn ffprobe() -> Result<PathBuf, String> {
    find_tool("ffprobe").ok_or_else(|| "ffprobe was not found next to ffmpeg.".to_string())
}

pub fn has_ffmpeg() -> bool {
    find_tool("ffmpeg").is_some()
}

fn base_cmd(exe: &Path) -> Command {
    use std::os::windows::process::CommandExt;
    let mut c = Command::new(exe);
    c.stdin(Stdio::null()).creation_flags(CREATE_NO_WINDOW);
    c
}

pub struct Outcome {
    pub ok: bool,
    pub stdout: Vec<u8>,
    pub stderr: String,
}

/// Runs a tool to completion and collects its output.
pub fn exec(exe: &Path, args: &[OsString]) -> Result<Outcome, String> {
    let out = base_cmd(exe).args(args).stdout(Stdio::piped()).stderr(Stdio::piped()).output().map_err(|e| format!("{}: {e}", exe.display()))?;
    Ok(Outcome { ok: out.status.success(), stdout: out.stdout, stderr: String::from_utf8_lossy(&out.stderr).into_owned() })
}

/// Last few non-empty stderr lines, for error messages.
pub fn tail(stderr: &str) -> String {
    let lines: Vec<&str> = stderr.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let start = lines.len().saturating_sub(3);
    lines[start..].join(" | ")
}

/// Runs ffmpeg with `-progress pipe:1` and reports 0..=1 progress; `cancel` kills the child.
pub fn exec_progress(exe: &Path, args: &[OsString], duration: f64, cancel: &AtomicBool, prog: &mut dyn FnMut(f64)) -> Result<String, String> {
    let mut child = base_cmd(exe).args(args).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("{}: {e}", exe.display()))?;
    let mut err_pipe = child.stderr.take().ok_or("ffmpeg: no stderr pipe")?;
    let err_thread = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = err_pipe.read_to_string(&mut s);
        s
    });
    let stdout = child.stdout.take().ok_or("ffmpeg: no stdout pipe")?;
    let mut cancelled = false;
    for line in BufReader::new(stdout).lines().map_while(Result::ok) {
        if cancel.load(Ordering::Relaxed) {
            cancelled = true;
            let _ = child.kill();
            break;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        match k.trim() {
            "out_time_us" | "out_time_ms" => {
                if let Ok(us) = v.trim().parse::<i64>()
                    && duration > 0.0
                {
                    prog((us as f64 / 1_000_000.0 / duration).clamp(0.0, 1.0));
                }
            }
            "progress" if v.trim() == "end" => prog(1.0),
            _ => {}
        }
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    let stderr = err_thread.join().unwrap_or_default();
    if cancelled || cancel.load(Ordering::Relaxed) {
        return Err("cancelled".into());
    }
    if status.success() { Ok(stderr) } else { Err(format!("ffmpeg failed: {}", tail(&stderr))) }
}

/// Decodes the first frame of anything (GIF, AVIF, HEIC, TIFF...) into PNG bytes.
pub fn decode_image(path: &Path) -> Result<Vec<u8>, String> {
    let exe = ffmpeg()?;
    let mut args: Vec<OsString> = vec!["-v".into(), "error".into(), "-nostdin".into(), "-i".into(), path.as_os_str().to_os_string()];
    args.extend(["-frames:v", "1", "-f", "image2pipe", "-c:v", "png", "-"].map(OsString::from));
    let out = exec(&exe, &args)?;
    if !out.ok || out.stdout.is_empty() {
        return Err(format!("ffmpeg decode failed: {}", tail(&out.stderr)));
    }
    Ok(out.stdout)
}

#[derive(Clone, Debug, Default)]
pub struct MediaInfo {
    pub duration: f64,
    pub width: u32,
    pub height: u32,
    pub video: String,
    pub audio: String,
    pub bitrate: u64,
    pub fps: f64,
}

fn field<'a>(j: &'a Json, key: &str) -> Option<&'a Json> {
    match j {
        Json::Obj(o) => o.iter().find(|(k, _)| k == key).map(|(_, v)| v),
        _ => None,
    }
}

fn as_f64(j: Option<&Json>) -> Option<f64> {
    match j? {
        Json::Num(n) => Some(*n),
        Json::Str(s) => s.trim().parse().ok(),
        _ => None,
    }
}

fn as_str(j: Option<&Json>) -> String {
    match j {
        Some(Json::Str(s)) => s.clone(),
        Some(other) => other.scalar(),
        None => String::new(),
    }
}

/// Parses `ffprobe -print_format json -show_format -show_streams` output.
pub fn parse_probe(text: &str) -> Result<MediaInfo, String> {
    let j = json::parse(text)?;
    let mut info = MediaInfo::default();
    if let Some(Json::Arr(streams)) = field(&j, "streams") {
        for s in streams {
            match as_str(field(s, "codec_type")).as_str() {
                "video" if info.video.is_empty() => {
                    info.video = as_str(field(s, "codec_name"));
                    info.width = as_f64(field(s, "width")).unwrap_or(0.0) as u32;
                    info.height = as_f64(field(s, "height")).unwrap_or(0.0) as u32;
                    if let Some((a, b)) = as_str(field(s, "r_frame_rate")).split_once('/') {
                        let (a, b): (f64, f64) = (a.parse().unwrap_or(0.0), b.parse().unwrap_or(0.0));
                        if b > 0.0 && a > 0.0 && a / b < 1000.0 {
                            info.fps = a / b;
                        }
                    }
                    if info.duration == 0.0 {
                        info.duration = as_f64(field(s, "duration")).unwrap_or(0.0);
                    }
                }
                "audio" if info.audio.is_empty() => {
                    info.audio = as_str(field(s, "codec_name"));
                    if info.duration == 0.0 {
                        info.duration = as_f64(field(s, "duration")).unwrap_or(0.0);
                    }
                }
                _ => {}
            }
        }
    }
    if let Some(f) = field(&j, "format") {
        let d = as_f64(field(f, "duration")).unwrap_or(0.0);
        if d > 0.0 {
            info.duration = d;
        }
        info.bitrate = as_f64(field(f, "bit_rate")).unwrap_or(0.0) as u64;
    }
    Ok(info)
}

pub fn probe(path: &Path) -> Result<MediaInfo, String> {
    let exe = ffprobe()?;
    let args: Vec<OsString> = vec!["-v".into(), "error".into(), "-print_format".into(), "json".into(), "-show_format".into(), "-show_streams".into(), path.as_os_str().to_os_string()];
    let out = exec(&exe, &args)?;
    if !out.ok {
        return Err(format!("ffprobe failed: {}", tail(&out.stderr)));
    }
    parse_probe(&String::from_utf8_lossy(&out.stdout))
}

/// `HH:MM:SS.mmm` for display.
pub fn fmt_duration(secs: f64) -> String {
    let ms = (secs.max(0.0) * 1000.0).round() as u64;
    format!("{:02}:{:02}:{:02}.{:03}", ms / 3_600_000, (ms / 60_000) % 60, (ms / 1000) % 60, ms % 1000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_json_is_parsed() {
        let json = r#"{"streams":[{"codec_type":"video","codec_name":"h264","width":1920,"height":1080,"r_frame_rate":"30000/1001","duration":"12.500"},{"codec_type":"audio","codec_name":"aac"}],"format":{"duration":"12.500000","bit_rate":"4500000"}}"#;
        let i = parse_probe(json).unwrap();
        assert_eq!((i.width, i.height), (1920, 1080));
        assert_eq!(i.video, "h264");
        assert_eq!(i.audio, "aac");
        assert!((i.fps - 29.97).abs() < 0.01);
        assert!((i.duration - 12.5).abs() < 1e-6);
        assert_eq!(i.bitrate, 4_500_000);
        let audio_only = parse_probe(r#"{"streams":[{"codec_type":"audio","codec_name":"mp3","duration":"3.0"}],"format":{}}"#).unwrap();
        assert_eq!(audio_only.duration, 3.0);
        assert_eq!(audio_only.width, 0);
        assert!(parse_probe("not json").is_err());
    }

    #[test]
    fn tool_search_and_formatting() {
        assert!(!search_dirs().is_empty());
        assert_eq!(fmt_duration(3723.004), "01:02:03.004");
        assert_eq!(tail("a\n\nb\nc\nd\n"), "b | c | d");
        assert_eq!(tail(""), "");
        // when ffmpeg is installed on this machine it must be found and runnable
        if let Ok(exe) = ffmpeg() {
            let out = exec(&exe, &["-version".into()]).unwrap();
            assert!(out.ok && out.stdout.starts_with(b"ffmpeg version"));
            assert!(decode_image(Path::new("definitely-missing-file.png")).is_err());
        }
    }
}
