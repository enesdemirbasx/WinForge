//! Update history (M4): one line per update attempt in `%ProgramFiles%\WinForge\update-history.txt`.
use super::*;

const LIMIT: usize = 50;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct UpdateLog {
    pub ts: u64,
    pub channel: String,
    pub version: String,
    pub ok: bool,
    pub note: String,
}

pub(crate) fn history_file() -> PathBuf {
    home().join("update-history.txt")
}

/// One line can carry no `|` or line break.
fn clean(s: &str) -> String {
    s.replace(['|', '\r', '\n'], " ").trim().to_string()
}

pub(crate) fn encode_line(e: &UpdateLog) -> String {
    format!("{}|{}|{}|{}|{}", e.ts, clean(&e.channel), clean(&e.version), if e.ok { "ok" } else { "fail" }, clean(&e.note))
}

pub(crate) fn parse_line(line: &str) -> Option<UpdateLog> {
    let mut p = line.splitn(5, '|');
    let ts = p.next()?.trim().parse().ok()?;
    let channel = p.next()?.to_string();
    let version = p.next()?.to_string();
    let ok = match p.next()? {
        "ok" => true,
        "fail" => false,
        _ => return None,
    };
    Some(UpdateLog { ts, channel, version, ok, note: p.next().unwrap_or("").to_string() })
}

/// Oldest first.
pub(crate) fn parse(text: &str) -> Vec<UpdateLog> {
    text.lines().filter_map(parse_line).collect()
}

pub(crate) fn load(path: &Path) -> Vec<UpdateLog> {
    fs::read_to_string(path).map(|t| parse(&t)).unwrap_or_default()
}

/// Appends one entry, keeping the newest `LIMIT` lines. The same result as the last line is not repeated (an hourly
/// "Up to date" run would otherwise fill the whole history and push real updates out). Best effort: a failed write
/// never fails an update.
pub(crate) fn record(path: &Path, entry: UpdateLog) {
    let mut lines: Vec<String> = fs::read_to_string(path).map(|t| t.lines().map(str::to_string).collect()).unwrap_or_default();
    let same = lines.iter().rev().filter_map(|l| parse_line(l)).next().is_some_and(|last| {
        last.ok == entry.ok && last.channel == clean(&entry.channel) && last.version == clean(&entry.version) && last.note == clean(&entry.note)
    });
    if same {
        return;
    }
    lines.push(encode_line(&entry));
    let over = lines.len().saturating_sub(LIMIT);
    lines.drain(..over);
    let _ = fs::write(path, lines.join("\n") + "\n");
}

/// Days since 1970-01-01 to (year, month, day): Howard Hinnant's civil_from_days.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// `YYYY-MM-DD HH:MM` in UTC.
pub(crate) fn format_time(ts: u64) -> String {
    let days = (ts / 86_400) as i64;
    let secs = ts % 86_400;
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", secs / 3600, secs % 3600 / 60)
}

/// `YYYY-MM-DD HH:MM` in the computer's own time zone (what the taskbar clock shows);
/// falls back to the UTC text when the conversion fails.
pub(crate) fn format_time_local(ts: u64) -> String {
    use windows::Win32::Foundation::SYSTEMTIME;
    use windows::Win32::System::Time::SystemTimeToTzSpecificLocalTime;
    let days = (ts / 86_400) as i64;
    let secs = ts % 86_400;
    let (y, m, d) = civil_from_days(days);
    let utc = SYSTEMTIME {
        wYear: y as u16,
        wMonth: m as u16,
        wDayOfWeek: 0,
        wDay: d as u16,
        wHour: (secs / 3600) as u16,
        wMinute: (secs % 3600 / 60) as u16,
        wSecond: (secs % 60) as u16,
        wMilliseconds: 0,
    };
    let mut local = SYSTEMTIME::default();
    if unsafe { SystemTimeToTzSpecificLocalTime(None, &utc, &mut local) }.is_ok() && local.wYear > 0 {
        return format!("{:04}-{:02}-{:02} {:02}:{:02}", local.wYear, local.wMonth, local.wDay, local.wHour, local.wMinute);
    }
    format_time(ts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_round_trips_and_junk_is_skipped() {
        let e = UpdateLog { ts: 1_700_000_000, channel: "developer".into(), version: "v0.9.3-dev.2".into(), ok: false, note: "HTTP 404 | retry\nlater".into() };
        let line = encode_line(&e);
        assert_eq!(line.matches('|').count(), 4);
        let back = parse_line(&line).unwrap();
        assert_eq!(back.ts, e.ts);
        assert_eq!(back.ok, false);
        assert_eq!(back.note, "HTTP 404 retry later");
        assert!(parse_line("garbage").is_none());
        assert!(parse_line("1|developer|v1|maybe|x").is_none());
        assert_eq!(parse("1|stable|v1|ok|a\nbad\n2|stable|v2|fail|b").len(), 2);
    }

    #[test]
    fn times_are_utc_dates() {
        assert_eq!(format_time(0), "1970-01-01 00:00");
        assert_eq!(format_time(1_700_000_000), "2023-11-14 22:13");
        assert_eq!(format_time(951_782_400), "2000-02-29 00:00");
    }

    #[test]
    fn the_history_keeps_the_newest_lines() {
        let dir = env::temp_dir().join(format!("winforge-hist-test-{}", std::process::id()));
        let f = dir.join("h.txt");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for i in 0..60u64 {
            record(&f, UpdateLog { ts: i, channel: "stable".into(), version: format!("v1.{i}"), ok: true, note: String::new() });
        }
        let all = load(&f);
        assert_eq!(all.len(), LIMIT);
        assert_eq!(all.first().unwrap().ts, 10);
        assert_eq!(all.last().unwrap().ts, 59);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn repeated_results_are_not_written_again() {
        let dir = env::temp_dir().join(format!("winforge-hist-rep-{}", std::process::id()));
        let f = dir.join("h.txt");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let e = |ts, ok, note: &str| UpdateLog { ts, channel: "stable".into(), version: "v0.9.0".into(), ok, note: note.into() };
        record(&f, e(1, true, "Up to date"));
        record(&f, e(2, true, "Up to date"));
        assert_eq!(load(&f).len(), 1);
        record(&f, e(3, false, "HTTP 404"));
        record(&f, e(4, false, "HTTP 404"));
        record(&f, e(5, true, "Up to date"));
        let all = load(&f);
        assert_eq!(all.iter().map(|x| x.ts).collect::<Vec<_>>(), vec![1, 3, 5]);
        let _ = fs::remove_dir_all(&dir);
    }
}
