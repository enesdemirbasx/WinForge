//! A plugin's change journal on disk (format and tests: common/src/journal.rs, file ops and playback tests: journal/ops.rs).
//! Lives in Program Files (admin-only): the elevated uninstall replays it, so a file a user could plant or edit would be a way to write any HKLM value.
use crate::*;
pub(crate) use i18n::journal::{Applied, Entry, svc_mode};

mod ops;

pub(crate) struct Journal(PathBuf);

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
        let j = Journal(program_files().join(r"WinRust\journal").join(format!("{plugin}.txt")));
        match fs::metadata(&j.0) {
            Ok(_) => {
                ops::entries_at(&j.0)?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir_all(j.0.parent().unwrap()).map_err(|e| e.to_string())?;
                let text: String = legacy().iter().filter_map(Entry::line).map(|l| l + "\n").collect();
                let mut f = fs::OpenOptions::new().write(true).create_new(true).open(&j.0)
                    .map_err(|e| format!("{}: {e}", j.0.display()))?;
                f.write_all(text.as_bytes()).and_then(|_| f.sync_all())
                    .map_err(|e| format!("{}: {e}", j.0.display()))?;
            }
            Err(e) => return Err(format!("{}: {e}", j.0.display())),
        }
        Ok(j)
    }

    pub(crate) fn set_reg(&self, key: &str, name: &str, ty: &str, data: &str) -> Result<(), String> {
        let entry = Entry::Reg { key: key.into(), name: name.into(), old: reg_get(key, name)? };
        let applied = as_written(ty, data).map(|(t, d)| Applied::Reg(Some((t, d))));
        ops::record_and_apply(&self.0, entry, applied, || run("reg", &["add", key, "/v", name, "/t", ty, "/d", data, "/f"]))
    }

    pub(crate) fn set_svc(&self, name: &str, mode: &str) -> Result<(), String> {
        let k = svc_key(name);
        let old = svc_mode(reg_dword(&k, "Start"), reg_dword(&k, "DelayedAutostart")).ok_or(tf!("служба {name}: неизвестный тип запуска", "service {name}: unknown start type", ar: "الخدمة {name}: نوع بدء غير معروف", ja: "サービス {name}: 開始の種類が不明です", pt: "serviço {name}: tipo de início desconhecido", zh: "服务 {name}：未知的启动类型", es: "servicio {name}: tipo de inicio desconocido", de: "Dienst {name}: unbekannter Starttyp", fr: "service {name} : type de démarrage inconnu", tr: "servis {name}: bilinemeyen başlangıç tipi", tw: "服務 {name}：未知的啟動類型", uk: "служба {name}: невідомий тип запуску", pl: "usługa {name}: nieznany typ uruchomienia"))?;
        ops::record_and_apply(&self.0, Entry::Svc { name: name.into(), mode: old.into() }, Some(Applied::Svc(mode.into())), || run("sc.exe", &["config", name, "start=", mode]))
    }

    /// Puts everything back while the plugin stays installed. The journal stays too, empty: a missing one would be taken
    /// for an install by a launcher from before the journal and be filled with Windows' defaults (`open`).
    pub(crate) fn give_back(&self) -> Result<(), String> {
        ops::play_back_with(&self.0, restore)?;
        fs::write(&self.0, "").map_err(|e| format!("{}: {e}", self.0.display()))
    }

    /// Puts everything back for an uninstall. The journal is deleted only when every entry was restored.
    pub(crate) fn undo(&self) -> Result<(), String> {
        ops::play_back_with(&self.0, restore)?;
        let _ = fs::remove_file(&self.0);
        let _ = fs::remove_dir(self.0.parent().unwrap()); // only when empty
        Ok(())
    }
}

fn restore(e: &Entry, applied: Option<&Applied>) -> Result<(), String> {
    ops::restore_checked_with(e, applied, run, reg_get, svc_now, soft)
}
