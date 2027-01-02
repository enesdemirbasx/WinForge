//! Job history: one `time|kind|ok|title|note` line per finished operation under
//! `%LOCALAPPDATA%\WinForge\MediaForge\history.txt`, trimmed to the newest `LIMIT` entries.
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const LIMIT: usize = 200;

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// `YYYY-MM-DD HH:MM:SSZ` (UTC).
    pub time: String,
    /// `convert`, `image`, `bg`, `video`, `ico` …
    pub kind: String,
    pub ok: bool,
    /// Short description, usually the input file name.
    pub title: String,
    /// Output path on success, error message on failure.
    pub note: String,
}

pub fn history_dir() -> PathBuf {
    match std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
        Some(v) => PathBuf::from(v).join("WinForge").join("MediaForge"),
        None => std::env::temp_dir().join("WinForge-MediaForge"),
    }
}

pub fn history_path() -> PathBuf {
    history_dir().join("history.txt")
}

/// Civil UTC date from days since 1970-01-01 (Howard Hinnant's algorithm).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m as u32, d as u32)
}

/// `YYYY-MM-DD HH:MM:SSZ` for a unix timestamp in seconds.
pub fn fmt_time(unix_secs: i64) -> String {
    let days = unix_secs.div_euclid(86_400);
    let secs = unix_secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}Z", secs / 3600, (secs / 60) % 60, secs % 60)
}

pub fn now() -> String {
    let s = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    fmt_time(s)
}

fn clean(s: &str) -> String {
    s.replace(['|', '\r', '\n'], " ").trim().chars().take(400).collect()
}

pub fn format_entry(e: &Entry) -> String {
    format!("{}|{}|{}|{}|{}", clean(&e.time), clean(&e.kind), if e.ok { "ok" } else { "fail" }, clean(&e.title), clean(&e.note))
}

pub fn parse_entry(line: &str) -> Option<Entry> {
    let mut it = line.splitn(5, '|');
    let time = it.next()?.trim().to_string();
    let kind = it.next()?.trim().to_string();
    let status = it.next()?.trim();
    let title = it.next()?.trim().to_string();
    let note = it.next().unwrap_or("").trim().to_string();
    if time.is_empty() || kind.is_empty() {
        return None;
    }
    Some(Entry { time, kind, ok: status == "ok", title, note })
}

pub fn load_from(path: &Path) -> Vec<Entry> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut v: Vec<Entry> = text.lines().filter_map(parse_entry).collect();
    v.reverse(); // newest first
    v
}

/// Newest first.
pub fn load() -> Vec<Entry> {
    load_from(&history_path())
}

pub fn record_to(path: &Path, e: &Entry) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|err| format!("{}: {err}", dir.display()))?;
    }
    let mut lines: Vec<String> = load_from(path).into_iter().rev().map(|x| format_entry(&x)).collect();
    lines.push(format_entry(e));
    if lines.len() > LIMIT {
        let drop = lines.len() - LIMIT;
        lines.drain(0..drop);
    }
    let mut text = lines.join("\n");
    text.push('\n');
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text.as_bytes()).map_err(|err| format!("{}: {err}", tmp.display()))?;
    if fs::rename(&tmp, path).is_err() {
        let _ = fs::remove_file(&tmp);
        let mut f = OpenOptions::new().create(true).append(true).open(path).map_err(|err| format!("{}: {err}", path.display()))?;
        f.write_all(format!("{}\n", format_entry(e)).as_bytes()).map_err(|err| format!("{}: {err}", path.display()))?;
    }
    Ok(())
}

/// Appends a result line. History is a convenience: a failure to write it never fails the job.
pub fn record(kind: &str, ok: bool, title: &str, note: &str) {
    let _ = record_to(&history_path(), &Entry { time: now(), kind: kind.into(), ok, title: title.into(), note: note.into() });
}

pub fn clear() {
    let _ = fs::remove_file(history_path());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_time_formats_known_instants() {
        assert_eq!(fmt_time(0), "1970-01-01 00:00:00Z");
        assert_eq!(fmt_time(951_782_400), "2000-02-29 00:00:00Z");
        assert_eq!(fmt_time(1_793_664_000), "2026-11-03 00:00:00Z");
        assert!(now().ends_with('Z') && now().len() == 20);
    }

    #[test]
    fn entries_round_trip_and_pipes_are_neutralised() {
        let e = Entry { time: "2027-01-02 10:00:00Z".into(), kind: "convert".into(), ok: true, title: "a|b.png".into(), note: "C:\\out\\x|y.jpg\nsecond".into() };
        let line = format_entry(&e);
        assert_eq!(line.matches('|').count(), 4);
        let back = parse_entry(&line).unwrap();
        assert!(back.ok && back.title == "a b.png" && back.note == "C:\\out\\x y.jpg second");
        assert!(parse_entry("garbage").is_none());
        let fail = parse_entry("2027-01-02 10:00:00Z|video|fail|clip.mp4|ffmpeg failed: boom").unwrap();
        assert!(!fail.ok && fail.note == "ffmpeg failed: boom");
    }

    #[test]
    fn history_is_trimmed_and_read_newest_first() {
        let dir = std::env::temp_dir().join(format!("mf-jobs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("history.txt");
        for i in 0..(LIMIT + 5) {
            let e = Entry { time: fmt_time(i as i64), kind: "convert".into(), ok: true, title: format!("f{i}.png"), note: String::new() };
            record_to(&path, &e).unwrap();
        }
        let all = load_from(&path);
        assert_eq!(all.len(), LIMIT);
        assert_eq!(all[0].title, format!("f{}.png", LIMIT + 4), "newest first");
        assert!(load_from(&dir.join("missing.txt")).is_empty());
        let _ = fs::remove_dir_all(&dir);
    }
}
