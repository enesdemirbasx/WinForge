//! A plugin's change journal on disk (format and tests: common/src/journal.rs, file ops and playback tests: journal/ops.rs).
//! Lives in Program Files (admin-only): the elevated uninstall replays it, so a file a user could plant or edit would be a way to write any HKLM value.
use crate::*;
pub(crate) use i18n::journal::{Applied, Entry, svc_mode};

mod ops;

pub(crate) struct Journal {
    path: PathBuf,
    plugin: String,
    /// Transaction id of the run that opened it: written into the journal with every change it records.
    tx: String,
    ts: u64,
}

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub(crate) fn svc_key(name: &str) -> String {
    format!(r"HKLM\SYSTEM\CurrentControlSet\Services\{name}")
}

/// A value as the journal stores it: (type, data), DWORD data in decimal. None = no such value.
/// Err = the value may be there but could not be read: taken for absent, uninstall would delete it.
pub(crate) fn reg_get(key: &str, name: &str) -> Result<Option<(String, String)>, String> {
    let path = i18n::reg::user_path(key);
    let o = match out("reg", &["query", key, "/v", name]) {
        Ok(o) => o,
        Err(e) if i18n::reg::exists(&path, Some(name)) => return Err(e),
        Err(_) => return Ok(None),
    };
    let bad = || format!("reg query {key} /v {name}: {}", o.trim());
    let (ty, d) = i18n::reg::value(&o).ok_or_else(bad)?;
    // text is read natively: reg.exe prints it in the OEM code page, which garbles anything but Latin letters
    let d = if ty == "REG_DWORD" { i18n::reg::dword(&o).ok_or_else(bad)?.to_string() } else { i18n::reg::get_text(&path, name).unwrap_or_else(|| d.to_string()) };
    Ok(Some((ty.to_string(), d)))
}

/// What `reg add /t ty /d data` writes as the journal spells it (DWORD in decimal), so an undo can tell our value
/// from one the user set later. None for a type the journal cannot store.
fn as_written(ty: &str, data: &str) -> Option<(String, String)> {
    if ty.eq_ignore_ascii_case("REG_DWORD") {
        let v = match data.strip_prefix("0x").or_else(|| data.strip_prefix("0X")) {
            Some(h) => u32::from_str_radix(h, 16).ok()?,
            None => data.parse::<u32>().ok()?,
        };
        return Some(("REG_DWORD".into(), v.to_string()));
    }
    let up = ty.to_ascii_uppercase();
    (up == "REG_SZ" || up == "REG_EXPAND_SZ").then(|| (up, data.to_string()))
}

/// A service's current start mode as the journal spells it. None = no such service. Err = it exists but the mode
/// cannot be read (or is a driver's): the undo must not guess.
pub(crate) fn svc_now(name: &str) -> Result<Option<String>, String> {
    if !i18n::svc::exists(name) {
        return Ok(None);
    }
    i18n::svc::start_mode(name).map(|m| Some(m.to_string())).ok_or_else(|| tf!("служба {name}: не удалось прочитать тип запуска", "service {name}: could not read the start type", ar: "الخدمة {name}: تعذرت قراءة نوع البدء", ja: "サービス {name}: 開始の種類を読み取れませんでした", pt: "serviço {name}: não foi possível ler o tipo de início", zh: "服务 {name}：无法读取启动类型", es: "servicio {name}: no se pudo leer el tipo de inicio", de: "Dienst {name}: Starttyp konnte nicht gelesen werden", fr: "service {name} : impossible de lire le type de démarrage", tr: "servis {name}: başlangıç tipi okunamadı", tw: "服務 {name}：無法讀取啟動類型", uk: "служба {name}: не вдалося прочитати тип запуску", pl: "usługa {name}: nie udało się odczytać typu uruchomienia"))
}

impl Journal {
    /// Opens `plugin`'s journal. A missing one starts with `legacy()`: what a launcher from before the journal changed.
    pub(crate) fn open(plugin: &str, legacy: impl FnOnce() -> Vec<Entry>) -> Result<Journal, String> {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let ts = now_secs();
        let tx = crate::history::new_id(ts, SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
        let path = program_files().join(r"WinForge\journal").join(format!("{plugin}.txt"));
        match fs::metadata(&path) {
            Ok(_) => {
                ops::entries_at(&path)?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
                let text: String = legacy().iter().filter_map(Entry::line).map(|l| l + "\n").collect();
                let mut f = fs::OpenOptions::new().write(true).create_new(true).open(&path)
                    .map_err(|e| format!("{}: {e}", path.display()))?;
                f.write_all(text.as_bytes()).and_then(|_| f.sync_all())
                    .map_err(|e| format!("{}: {e}", path.display()))?;
            }
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
        Ok(Journal { path, plugin: plugin.to_string(), tx, ts })
    }

    pub(crate) fn set_reg(&self, key: &str, name: &str, ty: &str, data: &str) -> Result<(), String> {
        let entry = Entry::Reg { key: key.into(), name: name.into(), old: reg_get(key, name)? };
        let applied = as_written(ty, data).map(|(t, d)| Applied::Reg(Some((t, d))));
        ops::record_and_apply(&self.path, entry, applied, Some(&self.tx), || run("reg", &["add", key, "/v", name, "/t", ty, "/d", data, "/f"]))
    }

    pub(crate) fn set_svc(&self, name: &str, mode: &str) -> Result<(), String> {
        let k = svc_key(name);
        let old = svc_mode(reg_dword(&k, "Start"), reg_dword(&k, "DelayedAutostart")).ok_or(tf!("служба {name}: неизвестный тип запуска", "service {name}: unknown start type", ar: "الخدمة {name}: نوع بدء غير معروف", ja: "サービス {name}: 開始の種類が不明です", pt: "serviço {name}: tipo de início desconhecido", zh: "服务 {name}：未知的启动类型", es: "servicio {name}: tipo de inicio desconocido", de: "Dienst {name}: unbekannter Starttyp", fr: "service {name} : type de démarrage inconnu", tr: "servis {name}: bilinemeyen başlangıç tipi", tw: "服務 {name}：未知的啟動類型", uk: "служба {name}: невідомий тип запуску", pl: "usługa {name}: nieznany typ uruchomienia"))?;
        ops::record_and_apply(&self.path, Entry::Svc { name: name.into(), mode: old.into() }, Some(Applied::Svc(mode.into())), Some(&self.tx), || run("sc.exe", &["config", name, "start=", mode]))
    }

    /// Puts everything back while the plugin stays installed. The journal stays too, empty: a missing one would be taken
    /// for an install by a launcher from before the journal and be filled with Windows' defaults (`open`).
    pub(crate) fn give_back(&self) -> Result<(), String> {
        play_back(self)?;
        fs::write(&self.path, "").map_err(|e| format!("{}: {e}", self.path.display()))
    }

    /// Puts everything back for an uninstall. The journal is deleted only when every entry was restored.
    pub(crate) fn undo(&self) -> Result<(), String> {
        play_back(self)?;
        let _ = fs::remove_file(&self.path);
        let _ = fs::remove_dir(self.path.parent().unwrap()); // only when empty
        Ok(())
    }
}

/// Plays the journal back as one transaction, newest change first: an entry still holding what we wrote is restored,
/// one already back at its old value is skipped, and one changed by hand since is left alone with a warning.
fn play_back(j: &Journal) -> Result<(), String> {
    let recs = ops::entries_at(&j.path)?;
    let mut tx = crate::tx::Tx::new(j.tx.clone(), j.ts);
    tx.touch(&j.plugin);
    for r in &recs {
        match &r.applied {
            Some(a) => tx.record(r.entry.clone(), a.clone()),
            None => tx.record_old(r.entry.clone()),
        }
    }
    let outcomes = tx.rollback(current_state, restore);
    let mut errs = Vec::new();
    for (c, o) in tx.changes.iter().rev().zip(outcomes.iter()) {
        match o {
            crate::tx::Outcome::Restored | crate::tx::Outcome::Unchanged => {}
            crate::tx::Outcome::Skipped(now) => soft(&crate::tx::label(&c.entry), Err(left_alone_msg(now))),
            crate::tx::Outcome::Failed(e) => errs.push(e.clone()),
        }
    }
    let left = crate::tx::left_alone(&outcomes);
    if left > 0 {
        log(&format!("tx {}: {} of {} journal change(s) not put back", j.tx, left, recs.len()));
    }
    if !errs.is_empty() {
        return Err(errs.join("; "));
    }
    Ok(())
}

/// The current value or service state as the rollback compares it. A service that no longer exists stands for the old
/// state: nothing is left to put back, and `sc config` would fail on it anyway.
fn current_state(e: &Entry) -> Result<Applied, String> {
    match e {
        Entry::Reg { key, name, .. } => reg_get(key, name).map(Applied::Reg),
        Entry::Svc { name, mode } => Ok(match svc_now(name)? {
            Some(m) => Applied::Svc(m),
            None => Applied::Svc(mode.clone()),
        }),
    }
}

fn restore(e: &Entry) -> Result<(), String> {
    ops::restore_with(e, run, reg_get, soft)
}

fn left_alone_msg(now: &Applied) -> String {
    tf!("не тронуто: изменено вручную после установки (сейчас {})", "left alone: changed by hand after setup (now {})", ar: "تُرك كما هو: تم تغييره يدويًا بعد الإعداد (الآن {})", ja: "インストール後に手動で変更されたため変更しません (現在 {})", pt: "deixado como está: alterado manualmente após a instalação (agora {})", zh: "保持原样：安装后被手动更改（现为 {}）", es: "se deja tal cual: modificado a mano tras la instalación (ahora {})", de: "unverändert gelassen: nach der Installation von Hand geändert (jetzt {})", fr: "laissé tel quel : modifié à la main après l’installation (actuellement {})", tr: "dokunulmadı: kurulumdan sonra elle değiştirilmiş (şu an {})", tw: "保持原樣：安裝後已手動變更（目前為 {}）", uk: "не змінено: змінено вручну після встановлення (зараз {})", pl: "pozostawiono bez zmian: zmienione ręcznie po instalacji (teraz {})", ops::show(now))
}
