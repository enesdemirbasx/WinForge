use crate::probe::{Val, reg_set, reg_val, run, start_mode, task_enabled, tasks};
use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::PathBuf,
};
use winforge_common::{t, tf};

/// The undo journal of one apply run: a line is written before the change it undoes, and taken back when the change
/// fails, so an undo file holds only what really happened.
pub(crate) struct Log(File, PathBuf);

impl Log {
    pub(crate) fn line(&mut self, s: &str) -> Result<(), String> {
        writeln!(self.0, "{s}").and_then(|_| self.0.flush()).map_err(|e| e.to_string())
    }

    pub(crate) fn len(&self) -> u64 {
        self.0.metadata().map_or(0, |m| m.len())
    }

    /// Takes back the lines after `len`: what they undo did not happen. An empty undo file is removed at the end, so the
    /// group does not show as applied.
    pub(crate) fn cut(&self, len: u64) {
        let _ = OpenOptions::new().write(true).open(&self.1).and_then(|f| f.set_len(len));
    }

    /// Logs an undo entry before `op` runs, and rolls it back if `op` returns `false`.
    pub(crate) fn record(&mut self, entry: &str, op: impl FnOnce() -> bool) -> Result<bool, String> {
        let before = self.len();
        self.line(entry)?;
        let ok = op();
        if !ok { self.cut(before); }
        Ok(ok)
    }
}

/// The left-margin marker of an apply line: six columns in every language, so the text after it starts in the same column.
pub(crate) fn done(ok: bool) -> &'static str {
    if ok {
        t!("готово", "done  ", ar: "تم  ", ja: "完了  ", pt: "pronto", zh: "完成  ", es: "listo", de: "fertig  ", fr: "terminé  ", tr: "tamamlandı  ", tw: "完成  ", uk: "готово  ", pl: "gotowe  ")
    } else {
        t!("ОШИБКА", "FAILED", ar: "فشل", ja: "失敗  ", pt: "FALHOU", zh: "失败  ", es: "FALLÓ", de: "FEHLER", fr: "ÉCHEC", tr: "BAŞARISIZ", tw: "失敗", uk: "ПОМИЛКА", pl: "BŁĄD")
    }
}

pub(crate) fn apply_services(list: &[(&str, &str)], log: &mut Log) -> Result<u32, String> {
    apply_services_with(list, log, start_mode, winforge_common::svc::set_start, winforge_common::svc::stop)
}

pub(crate) fn apply_services_with(list: &[(&str, &str)], log: &mut Log, mut query: impl FnMut(&str) -> Option<&'static str>, mut set_start: impl FnMut(&str, &str) -> bool, mut stop: impl FnMut(&str) -> bool) -> Result<u32, String> {
    let mut failed = 0;
    for (svc, _) in list {
        match query(svc) {
            None => println!("{}", tf!("пропуск {0}: не найдена", "skip   {0}: not present", ar: "تخطي   {0}: غير موجودة", ja: "スキップ {0}: 見つかりません", pt: "ignorar {0}: não existe", zh: "跳过   {0}：不存在", es: "omite  {0}: no existe", de: "überspr. {0}: nicht vorhanden", fr: "ignoré   {0} : absent", tr: "atla   {0}: mevcut değil", tw: "略過   {0}：不存在", uk: "пропуск {0}: не знайдено", pl: "pomiń {0}: nie istnieje", svc)),
            Some("disabled") => println!("{}", tf!("пропуск {0}: уже отключена", "skip   {0}: already disabled", ar: "تخطي   {0}: معطّلة بالفعل", ja: "スキップ {0}: すでに無効です", pt: "ignorar {0}: já está desativado", zh: "跳过   {0}：已禁用", es: "omite  {0}: ya deshabilitado", de: "überspr. {0}: bereits deaktiviert", fr: "ignoré   {0} : déjà désactivé", tr: "atla   {0}: zaten kapalı", tw: "略過   {0}：已停用", uk: "пропуск {0}: уже вимкнено", pl: "pomiń {0}: już wyłączona", svc)),
            Some(mode) => {
                let ok = log.record(&format!("svc|{svc}|{mode}"), || set_start(svc, "disabled"))?;
                if ok { stop(svc); }
                failed += !ok as u32;
                println!("{}", tf!("{0}  {1}: {2} -> disabled", "{0}  {1}: {2} -> disabled", ar: "{0}  {1}: {2} -> معطّلة", ja: "{0}  {1}: {2} -> disabled", pt: "{0}  {1}: {2} -> disabled", zh: "{0}  {1}: {2} -> disabled", es: "{0}  {1}: {2} -> deshabilitado", fr: "{0}  {1} : {2} -> désactivé", tr: "{0}  {1}: {2} -> kapalı", tw: "{0}  {1}：{2} -> disabled", uk: "{0}  {1}: {2} -> вимкнено", pl: "{0}  {1}: {2} -> disabled", done(ok), svc, mode));
            }
        }
    }
    Ok(failed)
}

pub(crate) fn apply_regs(list: &[(&str, &str, u32, &str)], log: &mut Log) -> Result<u32, String> {
    let mut failed = 0;
    for (key, value, data, _) in list {
        let old = match reg_val(key, value) {
            Val::Dword(d) if d == *data => {
                println!("{}", tf!("пропуск {value}: уже {data}", "skip   {value}: already {data}", ar: "تخطي   {value}: بالفعل {data}", ja: "スキップ {value}: すでに {data}", pt: "ignorar {value}: já é {data}", zh: "跳过   {value}：已经是 {data}", es: "omite  {value}: ya es {data}", de: "überspr. {value}: bereits {data}", fr: "ignoré   {value} : déjà {data}", tr: "atla   {value}: zaten {data}", tw: "略過   {value}：已經是 {data}", uk: "пропуск {value}: уже {data}", pl: "pomiń {value}: już {data}"));
                continue;
            }
            Val::Other => {
                println!("{}", tf!("пропуск {value}: не DWORD, не трогаем", "skip   {value}: not a DWORD, left alone", ar: "تخطي   {value}: ليست DWORD، تُركت كما هي", ja: "スキップ {value}: DWORD ではないため変更しません", pt: "ignorar {value}: não é DWORD, mantido", zh: "跳过   {value}：不是 DWORD，保持不变", es: "omite  {value}: no es un DWORD, se deja como está", de: "überspr. {value}: kein DWORD, bleibt unverändert", fr: "ignoré   {value} : n’est pas un DWORD, laissé inchangé", tr: "atla   {value}: DWORD değil, dokunulmadı", tw: "略過   {value}：非 DWORD 類型，保持不變", uk: "пропуск {value}: не DWORD, не чіпаємо", pl: "pomiń {value}: to nie DWORD, pozostawiono bez zmian"));
                continue;
            }
            Val::Dword(d) => d.to_string(),
            Val::Missing => "-".into(),
        };
        let ok = log.record(&format!("reg|{key}|{value}|{old}"), || reg_set(key, value, *data))?;
        failed += !ok as u32;
        println!("{}", tf!("{0}  {value} = {data}", "{0}  {value} = {data}", ar: "{0}  {value} = {data}", ja: "{0}  {value} = {data}", pt: "{0}  {value} = {data}", zh: "{0}  {value} = {data}", es: "{0}  {value} = {data}", tw: "{0}  {value} = {data}", uk: "{0}  {value} = {data}", pl: "{0}  {value} = {data}", done(ok)));
    }
    Ok(failed)
}

pub(crate) fn apply_tasks(list: &[&str], log: &mut Log) -> Result<u32, String> {
    let mut failed = 0;
    for t in tasks(list) {
        if task_enabled(&t) != Some(true) {
            println!("{}", tf!("пропуск {t}: уже отключена", "skip   {t}: already disabled", ar: "تخطي   {t}: معطّلة بالفعل", ja: "スキップ {t}: すでに無効です", pt: "ignorar {t}: já está desativada", zh: "跳过   {t}：已禁用", es: "omite  {t}: ya deshabilitada", de: "überspr. {t}: bereits deaktiviert", fr: "ignoré   {t} : déjà désactivée", tr: "atla   {t}: zaten kapalı", tw: "略過   {t}：已停用", uk: "пропуск {t}: уже вимкнено", pl: "pomiń {t}: już wyłączone"));
            continue;
        }
        let ok = log.record(&format!("task|{t}"), || run("schtasks.exe", &["/change", "/tn", &t, "/disable"]).0)?;
        failed += !ok as u32;
        println!("{}", tf!("{0}  {t}: отключена", "{0}  {t}: disabled", ar: "{0}  {t}: معطّلة", ja: "{0}  {t}: 無効にしました", pt: "{0}  {t}: desativada", zh: "{0}  {t}：已禁用", es: "{0}  {t}: deshabilitada", de: "{0}  {t}: deaktiviert", fr: "{0}  {t} : désactivée", tr: "{0}  {t}: kapatıldı", tw: "{0}  {t}：已停用", uk: "{0}  {t}: вимкнено", pl: "{0}  {t}: wyłączone", done(ok)));
    }
    Ok(failed)
}

/// Opens (or creates) the undo file at `path` and runs `f` with its log. An empty file is removed afterwards, so a
/// group, category or item shows as applied only when something was really changed.
pub(crate) fn apply_file(path: PathBuf, f: impl FnOnce(&mut Log) -> Result<u32, String>) -> Result<(), String> {
    let dir = path.parent().unwrap();
    // a junction put there by another user must not be followed (and re-permissioned below)
    if fs::symlink_metadata(dir).is_ok_and(|m| m.file_type().is_symlink()) {
        let _ = fs::remove_dir(dir);
    }
    fs::create_dir_all(dir).map_err(|e| tf!("не удалось создать {}: {e} (запустите от администратора)", "cannot create {}: {e} (run as admin)", ar: "تعذر إنشاء {}: {e} (شغّل كمسؤول)", ja: "{} を作成できません: {e} (管理者として実行してください)", pt: "não foi possível criar {}: {e} (execute como administrador)", zh: "无法创建 {}：{e}（请以管理员身份运行）", es: "no se puede crear {}: {e} (ejecuta como administrador)", de: "{} kann nicht erstellt werden: {e} (als Administrator ausführen)", fr: "impossible de créer {} : {e} (exécutez en tant qu’administrateur)", tr: "{} oluşturulamadı: {e} (yönetici olarak aç)", tw: "無法建立 {}：{e}（請以系統管理員身分執行）", uk: "не вдалося створити {}: {e} (запустіть від адміністратора)", pl: "nie można utworzyć {}: {e} (uruchom jako administrator)", dir.display()))?;
    // only administrators may write here: the undo files are replayed elevated
    let d = dir.display().to_string();
    let _ = run("icacls.exe", &[&d, "/setowner", "*S-1-5-32-544", "/Q"]);
    let _ = run("icacls.exe", &[&d, "/inheritance:r", "/grant:r", "*S-1-5-32-544:(OI)(CI)F", "*S-1-5-18:(OI)(CI)F", "*S-1-5-32-545:(OI)(CI)RX", "/Q"]);
    let file = OpenOptions::new().create(true).append(true).open(&path).map_err(|e| tf!("{}: {e}", "{}: {e}", ar: "{}: {e}", ja: "{}: {e}", pt: "{}: {e}", zh: "{}: {e}", es: "{}: {e}", fr: "{} : {e}", tw: "{}：{e}", uk: "{}: {e}", pl: "{}: {e}", path.display()))?;
    let mut log = Log(file, path.clone());
    let result = f(&mut log);
    drop(log);
    // nothing was changed (all skipped, or an error before the first change): no undo file, so the item does not show as applied
    if fs::metadata(&path).is_ok_and(|m| m.len() == 0) {
        let _ = fs::remove_file(&path);
    }
    let failed = result?;
    println!("{}", tf!("\nИнформация для отмены сохранена в {}. Некоторые изменения вступят в силу после перезагрузки или выхода из учётной записи.", "\nUndo information saved to {}. Some changes need a reboot or sign-out.", ar: "\nحُفظت معلومات التراجع في {}. تحتاج بعض التغييرات إلى إعادة تشغيل أو تسجيل خروج.", ja: "\n元に戻す情報を {} に保存しました。一部の変更は再起動またはサインアウト後に有効になります。", pt: "\nInformações de desfazer salvas em {}. Algumas alterações exigem reiniciar ou sair da conta.", zh: "\n撤销信息已保存到 {}。部分更改需要重启或注销后生效。", es: "\nInformación para deshacer guardada en {}. Algunos cambios necesitan reiniciar o cerrar sesión.", de: "\nRückgängig-Informationen in {} gespeichert. Einige Änderungen erfordern einen Neustart oder eine Abmeldung.", fr: "\nInformations d’annulation enregistrées dans {}. Certaines modifications nécessitent un redémarrage ou une déconnexion.", tr: "\nGeri alma bilgisi {} konumuna kaydedildi. Bazı değişiklikler için yeniden başlatma veya oturumu kapatma gerekir.", tw: "\n還原資訊已儲存至 {}。部分變更需要重新啟動或登出後生效。", uk: "\nДані для скасування збережено у {}. Деякі зміни набудуть чинності після перезавантаження або виходу з облікового запису.", pl: "\nInformacje do wycofania zapisano w {}. Niektóre zmiany wymagają ponownego uruchomienia lub wylogowania.", path.display()));
    if failed > 0 { Err(tf!("не удалось применить изменения: {failed} (запустите от администратора)", "{failed} change(s) failed (run as administrator)", ar: "فشل {failed} تغيير(ات) (شغّل كمسؤول)", ja: "{failed} 件の変更に失敗しました (管理者として実行してください)", pt: "falha em {failed} alteração(ões) (execute como administrador)", zh: "{failed} 项更改失败（请以管理员身份运行）", es: "fallaron {failed} cambio(s) (ejecuta como administrador)", de: "{failed} Änderung(en) fehlgeschlagen (als Administrator ausführen)", fr: "{failed} modification(s) échouée(s) (exécutez en tant qu’administrateur)", tr: "{failed} değişiklik başarısız (yönetici olarak aç)", tw: "{failed} 項變更失敗（請以系統管理員身分執行）", uk: "не вдалося застосувати зміни: {failed} (запустіть від імені адміністратора)", pl: "{failed} zmian nie udało się zastosować (uruchom jako administrator)")) } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn temp_log() -> (Log, PathBuf) {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = env::temp_dir().join(format!("winforge-debloat-apply-{}-{id}.txt", std::process::id()));
        let f = OpenOptions::new().create(true).truncate(true).write(true).open(&path).unwrap();
        drop(f);
        let f = OpenOptions::new().create(true).append(true).open(&path).unwrap();
        (Log(f, path.clone()), path)
    }

    #[test]
    fn record_truncates_failed_entry_leaving_no_phantom_undo() {
        let (mut log, path) = temp_log();
        assert_eq!(log.len(), 0);
        let ok = log.record(r"reg|HKLM\Example|Value|-", || {
            assert_eq!(fs::read_to_string(&path).unwrap(), "reg|HKLM\\Example|Value|-\n");
            false
        }).unwrap();
        assert!(!ok);
        assert_eq!(log.len(), 0);
        drop(log);
        assert_eq!(fs::read_to_string(&path).unwrap(), "");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn record_keeps_only_succeeded_entries() {
        let (mut log, path) = temp_log();
        assert!(log.record(r"reg|HKLM\Example|First|-", || true).unwrap());
        let after_first = log.len();
        assert!(!log.record(r"task|\Vendor\Update", || false).unwrap());
        assert_eq!(log.len(), after_first);
        assert_eq!(fs::read_to_string(&path).unwrap(), "reg|HKLM\\Example|First|-\n");

        assert!(log.record("svc|DiagTrack|auto", || true).unwrap());
        drop(log);
        assert_eq!(fs::read_to_string(&path).unwrap(), "reg|HKLM\\Example|First|-\nsvc|DiagTrack|auto\n");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn apply_services_skips_stop_and_rolls_back_when_set_start_fails() {
        let (mut log, path) = temp_log();
        let mut stopped = Vec::new();
        let failed = apply_services_with(
            &[("FailSvc", "why")],
            &mut log,
            |_| Some("auto"),
            |_, _| false,
            |svc| {
                stopped.push(svc.to_owned());
                true
            },
        ).unwrap();
        assert_eq!(failed, 1);
        assert!(stopped.is_empty());
        assert_eq!(log.len(), 0);
        drop(log);
        assert_eq!(fs::read_to_string(&path).unwrap(), "");
        let _ = fs::remove_file(path);

        let (mut log, path) = temp_log();
        let mut stopped = Vec::new();
        let failed = apply_services_with(
            &[("Missing", ""), ("AlreadyOff", ""), ("OkSvc", ""), ("FailSvc", "")],
            &mut log,
            |svc| match svc {
                "Missing" => None,
                "AlreadyOff" => Some("disabled"),
                "OkSvc" => Some("auto"),
                "FailSvc" => Some("demand"),
                _ => unreachable!(),
            },
            |svc, mode| {
                assert_eq!(mode, "disabled");
                svc == "OkSvc"
            },
            |svc| {
                stopped.push(svc.to_owned());
                true
            },
        ).unwrap();
        assert_eq!(failed, 1);
        assert_eq!(stopped, ["OkSvc"]);
        drop(log);
        assert_eq!(fs::read_to_string(&path).unwrap(), "svc|OkSvc|auto\n");
        let _ = fs::remove_file(path);
    }
}
