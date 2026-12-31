//! File-backed journal operations and entry playback (also a test target, std + winforge-common only).
use std::{fs, io::Write, path::Path};
use winforge_common::journal::{Applied, Entry, Record, same, tx_line};
use winforge_common::tf;

pub(crate) fn entries_at(file: &Path) -> Result<Vec<Record>, String> {
    let path = file.display();
    let text = fs::read_to_string(file).map_err(|e| format!("{path}: {e}"))?;
    winforge_common::journal::parse_all(&text)
        .map_err(|line| tf!("{path}: повреждена строка журнала {line}", "{path}: invalid journal record on line {line}", ar: "{path}: سجل غير صالح في دفتر اليومية في السطر {line}", ja: "{path}: {line} 行目のジャーナル レコードが無効です", pt: "{path}: registro de diário inválido na linha {line}", zh: "{path}：第 {line} 行的日志记录无效", es: "{path}: registro del diario no válido en la línea {line}", de: "{path}: ungültiger Journaleintrag in Zeile {line}", fr: "{path} : enregistrement de journal invalide à la ligne {line}", tr: "{path}: {line} satırında geçersiz günlük kaydı", tw: "{path}：第 {line} 行的異動日誌記錄無效", uk: "{path}: пошкоджений рядок журналу {line}", pl: "{path}: nieprawidłowy wpis dziennika w wierszu {line}"))
}

fn cut_file(path: &Path, len: u64) {
    let _ = fs::OpenOptions::new().write(true).open(path).and_then(|f| {
        f.set_len(len)?;
        f.sync_all()
    });
}

/// Writes `e` down before the change it describes; a value already in the journal keeps its original.
/// `tx` is the transaction the change belongs to: a `tx` line is written first when the open one differs.
/// Returns the previous file length when new lines were appended, or `None` when nothing changed.
fn record_entry(path: &Path, e: Entry, applied: Option<&Applied>, tx: Option<&str>) -> Result<Option<u64>, String> {
    let recs = entries_at(path)?;
    let known = recs.iter().find(|x| x.entry.same(&e));
    let line = if known.is_some() {
        None
    } else {
        Some(e.line().ok_or(tf!("не могу сохранить старое значение: {e:?}", "cannot save the old value: {e:?}", ar: "لا يمكن حفظ القيمة القديمة: {e:?}", ja: "古い値を保存できません: {e:?}", pt: "não foi possível salvar o valor antigo: {e:?}", zh: "无法保存旧值：{e:?}", es: "no se puede guardar el valor anterior: {e:?}", de: "Der alte Wert kann nicht gespeichert werden: {e:?}", fr: "impossible d’enregistrer l’ancienne valeur : {e:?}", tr: "Eski değer kaydedilemiyor: {e:?}", tw: "無法儲存舊值：{e:?}", uk: "не вдалося зберегти старе значення: {e:?}", pl: "nie można zapisać starej wartości: {e:?}"))?)
    };
    let aline = applied.filter(|a| !known.and_then(|r| r.applied.as_ref()).is_some_and(|o| same(o, a))).and_then(|a| e.applied_line(a));
    if line.is_none() && aline.is_none() {
        return Ok(None);
    }
    let mut text = String::new();
    if let Some(t) = tx.filter(|t| recs.iter().rev().find_map(|r| r.tx.as_deref()) != Some(*t)) {
        let tline = tx_line(t).ok_or(tf!("не могу сохранить номер транзакции: {t}", "cannot save the transaction id: {t}", ar: "لا يمكن حفظ رقم المعاملة: {t}", ja: "トランザクション ID を保存できません: {t}", pt: "não foi possível salvar a ID da transação: {t}", zh: "无法保存事务编号：{t}", es: "no se puede guardar el id de la transacción: {t}", de: "Die Transaktions-ID kann nicht gespeichert werden: {t}", fr: "impossible d’enregistrer l’identifiant de transaction : {t}", tr: "işlem numarası kaydedilemiyor: {t}", tw: "無法儲存交易編號：{t}", uk: "не вдалося зберегти номер транзакції: {t}", pl: "nie można zapisać identyfikatora transakcji: {t}"))?;
        text.push_str(&tline);
        text.push('\n');
    }
    for l in line.iter().chain(aline.iter()) {
        text.push_str(l);
        text.push('\n');
    }
    let mut f = fs::OpenOptions::new().append(true).open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let before = f.metadata().map_err(|e| format!("{}: {e}", path.display()))?.len();
    if let Err(e) = f.write_all(text.as_bytes()).and_then(|_| f.sync_all()) {
        drop(f);
        cut_file(path, before);
        return Err(format!("{}: {e}", path.display()));
    }
    Ok(Some(before))
}

/// Appends `e` to the journal before running `op`, truncating back to the previous length if `op` fails.
/// A pre-existing entry for the same key or service is never removed when `op` fails.
pub(crate) fn record_and_apply(path: &Path, e: Entry, applied: Option<Applied>, tx: Option<&str>, op: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    let before = record_entry(path, e, applied.as_ref(), tx)?;
    let res = op();
    if res.is_err() {
        if let Some(len) = before {
            cut_file(path, len);
        }
    }
    res
}

fn ucpd_soft(name: &str, err: String, on_soft: &mut dyn FnMut(&str, Result<(), String>)) -> Result<(), String> {
    // UCPD denies this cosmetic value: never block uninstall (#299)
    if !name.eq_ignore_ascii_case("SearchboxTaskbarMode") {
        return Err(err);
    }
    on_soft(name, Err(err));
    Ok(())
}

pub(crate) fn restore_with(
    e: &Entry,
    mut run_cmd: impl FnMut(&str, &[&str]) -> Result<(), String>,
    mut read_reg: impl FnMut(&str, &str) -> Result<Option<(String, String)>, String>,
    mut on_soft: impl FnMut(&str, Result<(), String>),
) -> Result<(), String> {
    match e {
        // the change itself may have failed: a value that is not there is already restored
        Entry::Reg { key, name, old: None } => run_cmd("reg", &["delete", key, "/v", name, "/f"]).or_else(|e| {
            if matches!(read_reg(key, name), Ok(None)) {
                Ok(())
            } else {
                ucpd_soft(name, e, &mut on_soft)
            }
        }),
        Entry::Reg { key, name, old: Some((ty, d)) } => run_cmd("reg", &["add", key, "/v", name, "/t", ty, "/d", d, "/f"]).or_else(|e| ucpd_soft(name, e, &mut on_soft)),
        // stripped builds may have lost the service since: nothing to restore
        Entry::Svc { name, mode } => run_cmd("sc.exe", &["config", name, "start=", mode]).or_else(|e| if run_cmd("sc.exe", &["query", name]).is_err() { Ok(()) } else { Err(e) }),
    }
}

/// What a state looks like in a warning: type and data, or the service start mode.
pub(crate) fn show(a: &Applied) -> String {
    match a {
        Applied::Reg(None) => "-".into(),
        Applied::Reg(Some((ty, d))) => format!("{ty} {d}"),
        Applied::Svc(m) => m.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    const SB_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Search";
    const SH_KEY: &str = r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\SearchHost.exe";

    fn temp_journal(content: &str) -> PathBuf {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("winforge-install-journal-{}-{id}.txt", std::process::id()));
        fs::write(&path, content).unwrap();
        path
    }

    fn reg(key: &str, name: &str, old: Option<(&str, &str)>) -> Entry {
        Entry::Reg { key: key.into(), name: name.into(), old: old.map(|(t, d)| (t.into(), d.into())) }
    }

    #[test]
    fn restore_old_none_soft_warns_for_searchbox_when_ucpd_blocks_delete() {
        let entry = reg(SB_KEY, "SearchboxTaskbarMode", None);
        let mut warnings = Vec::new();
        let res = restore_with(
            &entry,
            |prog, args| {
                assert_eq!(prog, "reg");
                assert_eq!(args, ["delete", SB_KEY, "/v", "SearchboxTaskbarMode", "/f"]);
                Err("ERROR: Access is denied.".into())
            },
            |_, _| Ok(Some(("REG_DWORD".into(), "0".into()))),
            |what, r| warnings.push((what.to_string(), r)),
        );
        assert_eq!(res, Ok(()));
        assert_eq!(warnings, vec![("SearchboxTaskbarMode".into(), Err("ERROR: Access is denied.".into()))]);

        // Also soft-warns when reg_get itself fails to confirm absence, and matches case-insensitively.
        let mut warnings = Vec::new();
        let res = restore_with(
            &reg(SB_KEY, "searchboxtaskbarmode", None),
            |_, _| Err("denied".into()),
            |_, _| Err("read denied".into()),
            |what, r| warnings.push((what.to_string(), r)),
        );
        assert_eq!(res, Ok(()));
        assert_eq!(warnings, vec![("searchboxtaskbarmode".into(), Err("denied".into()))]);
    }

    #[test]
    fn restore_old_none_succeeds_silently_when_value_is_already_absent() {
        let mut warnings = Vec::new();
        for name in ["SearchboxTaskbarMode", "Debugger"] {
            let entry = reg(SB_KEY, name, None);
            let res = restore_with(
                &entry,
                |_, _| Err("not found".into()),
                |_, _| Ok(None),
                |what, r| warnings.push((what.to_string(), r)),
            );
            assert_eq!(res, Ok(()));
        }
        assert!(warnings.is_empty());
    }

    #[test]
    fn restore_old_none_returns_error_for_other_registry_values() {
        let entry = reg(SH_KEY, "Debugger", None);
        let mut warnings = Vec::new();
        let res = restore_with(
            &entry,
            |_, _| Err("access denied".into()),
            |_, _| Ok(Some(("REG_SZ".into(), "cmd.exe /c exit".into()))),
            |what, r| warnings.push((what.to_string(), r)),
        );
        assert_eq!(res, Err("access denied".into()));
        assert!(warnings.is_empty());

        let res = restore_with(
            &entry,
            |_, _| Err("access denied".into()),
            |_, _| Err("query failed".into()),
            |what, r| warnings.push((what.to_string(), r)),
        );
        assert_eq!(res, Err("access denied".into()));
        assert!(warnings.is_empty());
    }

    #[test]
    fn restore_old_some_soft_warns_only_for_searchbox() {
        let mut warnings = Vec::new();
        let res = restore_with(
            &reg(SB_KEY, "SearchboxTaskbarMode", Some(("REG_DWORD", "2"))),
            |prog, args| {
                assert_eq!(prog, "reg");
                assert_eq!(args, ["add", SB_KEY, "/v", "SearchboxTaskbarMode", "/t", "REG_DWORD", "/d", "2", "/f"]);
                Err("denied".into())
            },
            |_, _| panic!("reg_get must not run on old: Some"),
            |what, r| warnings.push((what.to_string(), r)),
        );
        assert_eq!(res, Ok(()));
        assert_eq!(warnings, vec![("SearchboxTaskbarMode".into(), Err("denied".into()))]);

        let mut warnings = Vec::new();
        let res = restore_with(
            &reg(SH_KEY, "Debugger", Some(("REG_SZ", "old.exe"))),
            |_, _| Err("denied".into()),
            |_, _| panic!("reg_get must not run on old: Some"),
            |what, r| warnings.push((what.to_string(), r)),
        );
        assert_eq!(res, Err("denied".into()));
        assert!(warnings.is_empty());
    }

    #[test]
    fn restore_svc_ignores_missing_service_and_propagates_existing_service_error() {
        let entry = Entry::Svc { name: "WSearch".into(), mode: "delayed-auto".into() };
        assert_eq!(
            restore_with(
                &entry,
                |prog, args| {
                    assert_eq!(prog, "sc.exe");
                    if args[0] == "config" { Err("missing".into()) } else { Err("1060".into()) }
                },
                |_, _| panic!("reg_get must not run for svc"),
                |_, _| panic!("soft must not run for svc"),
            ),
            Ok(())
        );
        assert_eq!(
            restore_with(
                &entry,
                |_, args| if args[0] == "config" { Err("denied".into()) } else { Ok(()) },
                |_, _| panic!("reg_get must not run for svc"),
                |_, _| panic!("soft must not run for svc"),
            ),
            Err("denied".into())
        );
    }

    #[test]
    fn record_and_apply_truncates_newly_appended_line_when_op_fails() {
        let path = temp_journal("");
        let entry = reg(SB_KEY, "SearchboxTaskbarMode", None);
        let err = record_and_apply(&path, entry, None, None, || {
            assert_eq!(fs::read_to_string(&path).unwrap(), format!("reg|{SB_KEY}|SearchboxTaskbarMode|-\n"));
            Err("ERROR: Access is denied.".into())
        });
        assert_eq!(err, Err("ERROR: Access is denied.".into()));
        assert_eq!(fs::read_to_string(&path).unwrap(), "");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn record_and_apply_keeps_prior_entries_when_new_entry_op_fails() {
        let first = format!("svc|WSearch|delayed-auto\nreg|{SH_KEY}|Debugger|-\n");
        let path = temp_journal(&first);
        let err = record_and_apply(&path, reg(SB_KEY, "SearchboxTaskbarMode", None), None, None, || {
            assert_eq!(fs::read_to_string(&path).unwrap(), format!("{first}reg|{SB_KEY}|SearchboxTaskbarMode|-\n"));
            Err("denied".into())
        });
        assert_eq!(err, Err("denied".into()));
        assert_eq!(fs::read_to_string(&path).unwrap(), first);

        // A later successful write appends cleanly after the preserved entries.
        record_and_apply(&path, reg(SB_KEY, "SearchboxTaskbarMode", Some(("REG_DWORD", "2"))), None, None, || Ok(())).unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            format!("{first}reg|{SB_KEY}|SearchboxTaskbarMode|REG_DWORD|2\n")
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn record_and_apply_never_deletes_preexisting_entry_when_op_fails() {
        let initial = format!("svc|WSearch|delayed-auto\nreg|{SB_KEY}|SearchboxTaskbarMode|REG_DWORD|2\n");
        let path = temp_journal(&initial);

        // Same registry value (even different casing and new old-value) must not append or truncate on failure.
        let err = record_and_apply(&path, reg(&SB_KEY.to_lowercase(), "searchboxtaskbarmode", None), None, None, || {
            assert_eq!(fs::read_to_string(&path).unwrap(), initial);
            Err("denied".into())
        });
        assert_eq!(err, Err("denied".into()));
        assert_eq!(fs::read_to_string(&path).unwrap(), initial);

        // Same service (case-insensitive) must also remain intact on failure.
        let err = record_and_apply(&path, Entry::Svc { name: "wsearch".into(), mode: "disabled".into() }, None, None, || {
            Err("sc failed".into())
        });
        assert_eq!(err, Err("sc failed".into()));
        assert_eq!(fs::read_to_string(&path).unwrap(), initial);

        let _ = fs::remove_file(path);
    }

    #[test]
    fn record_and_apply_rejects_unserializable_and_corrupt_journal_before_op() {
        let path = temp_journal("");
        let err = record_and_apply(&path, reg(SH_KEY, "Bad", Some(("REG_BINARY", "00ff"))), None, None, || {
            panic!("op must not run when entry cannot be serialized");
        });
        assert!(err.is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "");
        let _ = fs::remove_file(path);

        let corrupt = temp_journal("garbage\n");
        let err = record_and_apply(&corrupt, reg(SH_KEY, "Debugger", None), None, None, || {
            panic!("op must not run when journal is corrupt");
        });
        assert!(err.is_err());
        assert_eq!(fs::read_to_string(&corrupt).unwrap(), "garbage\n");
        let _ = fs::remove_file(corrupt);
    }

    #[test]
    fn applied_line_is_written_with_the_entry_and_only_when_it_changes() {
        let path = temp_journal("");
        let entry = reg(SB_KEY, "SearchboxTaskbarMode", Some(("REG_DWORD", "2")));
        let ours = Applied::Reg(Some(("REG_DWORD".into(), "0".into())));
        record_and_apply(&path, entry.clone(), Some(ours.clone()), None, || Ok(())).unwrap();
        let first = format!("reg|{SB_KEY}|SearchboxTaskbarMode|REG_DWORD|2\napplied|reg|{SB_KEY}|SearchboxTaskbarMode|REG_DWORD|0\n");
        assert_eq!(fs::read_to_string(&path).unwrap(), first);

        // The same value again (an update): the journal is left as it is, the original old value stays first.
        record_and_apply(&path, entry.clone(), Some(ours), None, || Ok(())).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), first);

        // A different value written later: only the applied line is appended; the last one wins on playback.
        let other = Applied::Reg(Some(("REG_DWORD".into(), "1".into())));
        record_and_apply(&path, entry, Some(other), None, || Ok(())).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.starts_with(&first));
        assert!(text.ends_with(&format!("applied|reg|{SB_KEY}|SearchboxTaskbarMode|REG_DWORD|1\n")));
        let recs = entries_at(&path).unwrap();
        assert_eq!(recs.len(), 1);
        assert_eq!(recs[0].entry, reg(SB_KEY, "SearchboxTaskbarMode", Some(("REG_DWORD", "2"))));
        assert_eq!(recs[0].applied, Some(Applied::Reg(Some(("REG_DWORD".into(), "1".into())))));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn failed_op_also_removes_the_applied_line_it_appended() {
        let path = temp_journal("");
        let entry = reg(SB_KEY, "SearchboxTaskbarMode", None);
        let ours = Applied::Reg(Some(("REG_DWORD".into(), "0".into())));
        let err = record_and_apply(&path, entry, Some(ours), None, || {
            assert_eq!(
                fs::read_to_string(&path).unwrap(),
                format!("reg|{SB_KEY}|SearchboxTaskbarMode|-\napplied|reg|{SB_KEY}|SearchboxTaskbarMode|REG_DWORD|0\n")
            );
            Err("denied".into())
        });
        assert_eq!(err, Err("denied".into()));
        assert_eq!(fs::read_to_string(&path).unwrap(), "");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn a_tx_line_opens_each_transaction_and_stays_while_it_is_open() {
        let path = temp_journal("");
        let entry = reg(SB_KEY, "SearchboxTaskbarMode", Some(("REG_DWORD", "2")));
        let ours = Applied::Reg(Some(("REG_DWORD".into(), "0".into())));
        record_and_apply(&path, entry.clone(), Some(ours), Some("1-0"), || Ok(())).unwrap();
        let first = format!("tx|1-0\nreg|{SB_KEY}|SearchboxTaskbarMode|REG_DWORD|2\napplied|reg|{SB_KEY}|SearchboxTaskbarMode|REG_DWORD|0\n");
        assert_eq!(fs::read_to_string(&path).unwrap(), first);

        // a second value in the same transaction does not repeat the tx line
        record_and_apply(&path, reg(SH_KEY, "Debugger", None), None, Some("1-0"), || Ok(())).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.starts_with(&first));
        assert_eq!(text.matches("tx|").count(), 1);

        // a later transaction writes its tx line before the applied line; each record keeps the tx that last wrote it
        let next = Applied::Reg(Some(("REG_DWORD".into(), "1".into())));
        record_and_apply(&path, entry, Some(next), Some("1-1"), || Ok(())).unwrap();
        let recs = entries_at(&path).unwrap();
        assert_eq!(recs.iter().map(|r| r.tx.as_deref()).collect::<Vec<_>>(), vec![Some("1-1"), Some("1-0")]);
        assert_eq!(recs[0].applied, Some(Applied::Reg(Some(("REG_DWORD".into(), "1".into())))));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn a_failed_op_also_removes_the_tx_line_it_appended() {
        let path = temp_journal("");
        let entry = reg(SB_KEY, "SearchboxTaskbarMode", None);
        let ours = Applied::Reg(Some(("REG_DWORD".into(), "0".into())));
        let err = record_and_apply(&path, entry, Some(ours), Some("2-0"), || {
            assert_eq!(
                fs::read_to_string(&path).unwrap(),
                format!("tx|2-0\nreg|{SB_KEY}|SearchboxTaskbarMode|-\napplied|reg|{SB_KEY}|SearchboxTaskbarMode|REG_DWORD|0\n")
            );
            Err("denied".into())
        });
        assert_eq!(err, Err("denied".into()));
        assert_eq!(fs::read_to_string(&path).unwrap(), "");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn an_unchanged_entry_writes_no_tx_line() {
        let initial = format!("reg|{SB_KEY}|SearchboxTaskbarMode|REG_DWORD|2\n");
        let path = temp_journal(&initial);
        let entry = reg(SB_KEY, "SearchboxTaskbarMode", Some(("REG_DWORD", "2")));
        let ours = Applied::Reg(Some(("REG_DWORD".into(), "0".into())));
        record_and_apply(&path, entry.clone(), Some(ours.clone()), Some("3-0"), || Ok(())).unwrap();
        let once = format!("{initial}tx|3-0\napplied|reg|{SB_KEY}|SearchboxTaskbarMode|REG_DWORD|0\n");
        assert_eq!(fs::read_to_string(&path).unwrap(), once);
        // same applied value again, even from another transaction: nothing is appended
        record_and_apply(&path, entry, Some(ours), Some("3-1"), || Ok(())).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), once);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn show_reads_like_a_journal_value() {
        assert_eq!(show(&Applied::Reg(None)), "-");
        assert_eq!(show(&Applied::Reg(Some(("REG_DWORD".into(), "3".into())))), "REG_DWORD 3");
        assert_eq!(show(&Applied::Svc("disabled".into())), "disabled");
    }
}

