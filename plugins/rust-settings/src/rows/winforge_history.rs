//! Recent WinForge update attempts, read from `%ProgramFiles%\WinForge\update-history.txt` (written by the updater:
//! one `ts|channel|version|ok/fail|note` line per attempt, oldest first).

use super::*;

const SHOWN: usize = 5;

#[derive(Debug, PartialEq, Eq)]
struct Entry {
    ts: u64,
    version: String,
    ok: bool,
}

fn parse(text: &str) -> Vec<Entry> {
    text.lines()
        .filter_map(|line| {
            let mut p = line.splitn(5, '|');
            let ts = p.next()?.trim().parse().ok()?;
            let _channel = p.next()?;
            let version = p.next()?.trim().to_string();
            let ok = match p.next()? {
                "ok" => true,
                "fail" => false,
                _ => return None,
            };
            Some(Entry { ts, version, ok })
        })
        .collect()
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
fn format_time(ts: u64) -> String {
    let days = (ts / 86_400) as i64;
    let secs = ts % 86_400;
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", secs / 3600, secs % 3600 / 60)
}

/// The same instant as `YYYY-MM-DD HH:MM` in the computer's own time zone, the clock the user reads
/// on their taskbar; falls back to the UTC text when the conversion fails.
fn local_time(ts: u64) -> String {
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
        return format!(
            "{:04}-{:02}-{:02} {:02}:{:02}",
            local.wYear, local.wMonth, local.wDay, local.wHour, local.wMinute
        );
    }
    format_time(ts)
}

/// The newest attempts, newest first; empty when nothing was recorded yet (no section is drawn then).
pub(super) fn history_rows() -> Vec<Row> {
    let path = winforge_common::install::home().join("update-history.txt");
    let entries = parse(&std::fs::read_to_string(path).unwrap_or_default());
    if entries.is_empty() {
        return Vec::new();
    }
    let mut rows = vec![Row::Header(
        t!("История обновлений", "Update history", ar: "سجل التحديثات", ja: "更新履歴", pt: "Histórico de atualizações", zh: "更新历史", es: "Historial de actualizaciones", de: "Update-Verlauf", fr: "Historique des mises à jour", tr: "Güncelleme geçmişi", tw: "更新記錄", ko: "업데이트 기록", uk: "Історія оновлень", pl: "Historia aktualizacji")
            .into(),
    )];
    for e in entries.iter().rev().take(SHOWN) {
        let state = if e.ok {
            t!("Успешно", "Succeeded", ar: "نجح", ja: "成功", pt: "Concluído", zh: "成功", es: "Correcto", de: "Erfolgreich", fr: "Réussi", tr: "Başarılı", tw: "成功", ko: "성공", uk: "Успішно", pl: "Powiodło się")
        } else {
            t!("Ошибка", "Failed", ar: "فشل", ja: "失敗", pt: "Falhou", zh: "失败", es: "Error", de: "Fehlgeschlagen", fr: "Échec", tr: "Başarısız", tw: "失敗", ko: "실패", uk: "Помилка", pl: "Niepowodzenie")
        };
        rows.push(Row::Info(format!("{} · {}", local_time(e.ts), e.version), state.into()));
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_parse_and_junk_is_skipped() {
        let text = "1798808882|stable|v0.9.0|fail|Güncelleme başarısız: 404\nbad\n1|developer|v1.0.0-rc.1|ok|\n2|stable|v1|maybe|x";
        let got = parse(text);
        assert_eq!(got, vec![
            Entry { ts: 1_798_808_882, version: "v0.9.0".into(), ok: false },
            Entry { ts: 1, version: "v1.0.0-rc.1".into(), ok: true },
        ]);
    }

    #[test]
    fn times_are_utc_dates() {
        assert_eq!(format_time(0), "1970-01-01 00:00");
        assert_eq!(format_time(1_700_000_000), "2023-11-14 22:13");
        assert_eq!(format_time(951_782_400), "2000-02-29 00:00");
    }

    #[test]
    fn empty_text_has_no_entries() {
        assert!(parse("").is_empty());
        assert!(parse("\n\n").is_empty());
    }
}
