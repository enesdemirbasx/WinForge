//! Тип запуска службы: чтение, изменение (нужны права администратора) и отмена изменения.
use super::wide;
use std::{fs, path::{Path, PathBuf}};
use winapi::um::{errhandlingapi::GetLastError, winsvc::*};

/// Служба не отвечает на запрос конфигурации.
pub const UNKNOWN: u8 = 255;
const UNDO_MAGIC: &str = "winforge-svc-undo";

/// Строка файла отмены: имя службы и прежний тип запуска.
fn undo_line(name: &str, prev: u8) -> String {
    format!("{name}|{prev}")
}

fn undo_path() -> PathBuf {
    let base = std::env::var_os("ProgramData").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
    base.join(UNDO_MAGIC).join("undo.txt")
}

fn record_at(path: &Path, name: &str, prev: u8) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut text = fs::read_to_string(path).unwrap_or_default();
    text.push_str(&undo_line(name, prev));
    text.push('\n');
    fs::write(path, text)
}

fn pop_at(path: &Path, name: &str) -> Option<u8> {
    let text = fs::read_to_string(path).ok()?;
    let mut lines: Vec<&str> = text.lines().collect();
    let idx = lines.iter().rposition(|l| l.split('|').next() == Some(name))?;
    let prev = lines[idx].split('|').nth(1)?.parse::<u8>().ok()?;
    lines.remove(idx);
    let mut rest = lines.join("\n");
    if !rest.is_empty() {
        rest.push('\n');
    }
    let _ = fs::write(path, rest);
    Some(prev)
}

/// Запоминает прежний тип запуска службы, чтобы изменение можно было отменить.
pub fn record_undo(name: &str, prev: u8) {
    let _ = record_at(&undo_path(), name, prev);
}

/// Есть ли для службы сохранённая отмена.
pub fn has_undo(name: &str) -> bool {
    fs::read_to_string(undo_path()).is_ok_and(|t| t.lines().any(|l| l.split('|').next() == Some(name)))
}

/// Возвращает прежний тип запуска из файла отмены (и убирает запись).
pub fn pop_undo(name: &str) -> Option<u8> {
    pop_at(&undo_path(), name)
}

/// Тип запуска по имени (открывает SCM; ошибка — UNKNOWN).
pub fn service_start(name: &str) -> u8 {
    unsafe {
        let scm = OpenSCManagerW(std::ptr::null(), std::ptr::null(), SC_MANAGER_CONNECT);
        if scm.is_null() {
            return UNKNOWN;
        }
        let s = read(scm, name);
        CloseServiceHandle(scm);
        s
    }
}

/// Тип запуска службы через уже открытый SCM.
pub(super) fn read(scm: SC_HANDLE, name: &str) -> u8 {
    unsafe {
        let n = wide(name);
        let svc = OpenServiceW(scm, n.as_ptr(), SERVICE_QUERY_CONFIG);
        if svc.is_null() {
            return UNKNOWN;
        }
        let (mut need, mut cfg) = (0u32, std::mem::zeroed::<QUERY_SERVICE_CONFIGW>());
        let mut ok = QueryServiceConfigW(svc, &mut cfg, std::mem::size_of::<QUERY_SERVICE_CONFIGW>() as u32, &mut need) != 0;
        if !ok && GetLastError() == 122 { // ERROR_INSUFFICIENT_BUFFER
            let mut buf = vec![0u64; need as usize / 8 + 8];
            ok = QueryServiceConfigW(svc, buf.as_mut_ptr() as *mut QUERY_SERVICE_CONFIGW, (buf.len() * 8) as u32, &mut need) != 0;
            if ok {
                let cfg = &*(buf.as_ptr() as *const QUERY_SERVICE_CONFIGW);
                let s = cfg.dwStartType as u8;
                CloseServiceHandle(svc);
                return s.min(4);
            }
        }
        CloseServiceHandle(svc);
        if ok { cfg.dwStartType as u8 } else { UNKNOWN }
    }
}

/// Меняет тип запуска службы (2 — автозапуск, 3 — вручную, 4 — отключена). Err — код Win32 (5 = нет прав).
pub fn set_start(name: &str, start: u8) -> Result<(), u32> {
    if start > 4 {
        return Err(87);
    }
    unsafe {
        let scm = OpenSCManagerW(std::ptr::null(), std::ptr::null(), SC_MANAGER_CONNECT);
        if scm.is_null() {
            return Err(GetLastError());
        }
        let n = wide(name);
        let svc = OpenServiceW(scm, n.as_ptr(), SERVICE_CHANGE_CONFIG);
        let res = if svc.is_null() {
            Err(GetLastError())
        } else {
            let ok = ChangeServiceConfigW(svc, SERVICE_NO_CHANGE, start as u32, SERVICE_NO_CHANGE, std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null());
            let r = if ok != 0 { Ok(()) } else { Err(GetLastError()) };
            CloseServiceHandle(svc);
            r
        };
        CloseServiceHandle(scm);
        res
    }
}

/// Название типа запуска на языке пользователя.
pub fn label(start: u8) -> &'static str {
    match start {
        0 => t!("Загрузка", "Boot", ar: "إقلاع", ja: "ブート", pt: "Inicialização", zh: "引导", es: "Arranque", de: "Start", fr: "Démarrage", tr: "Önyükleme", tw: "開機", uk: "Завантаження", pl: "Rozruch"),
        1 => t!("Система", "System", ar: "نظام", ja: "システム", pt: "Sistema", zh: "系统", es: "Sistema", de: "System", fr: "Système", tr: "Sistem", tw: "系統", uk: "Система", pl: "System"),
        2 => t!("Автозапуск", "Automatic", ar: "تلقائي", ja: "自動", pt: "Automático", zh: "自动", es: "Automático", de: "Automatisch", fr: "Automatique", tr: "Otomatik", tw: "自動", uk: "Автоматично", pl: "Automatyczny"),
        3 => t!("Вручную", "Manual", ar: "يدوي", ja: "手動", pt: "Manual", zh: "手动", es: "Manual", de: "Manuell", fr: "Manuel", tr: "El ile", tw: "手動", uk: "Вручну", pl: "Ręczny"),
        4 => t!("Отключена", "Disabled", ar: "معطّل", ja: "無効", pt: "Desativada", zh: "已禁用", es: "Deshabilitado", de: "Deaktiviert", fr: "Désactivé", tr: "Devre dışı", tw: "已停用", uk: "Вимкнено", pl: "Wyłączony"),
        _ => "—",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_entries_stack_per_service_and_pop_last() {
        let dir = std::env::temp_dir().join(format!("winforge-svcstart-{}", std::process::id()));
        let p = dir.join("undo.txt");
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(pop_at(&p, "Spooler"), None);
        record_at(&p, "Spooler", 2).unwrap();
        record_at(&p, "DiagTrack", 3).unwrap();
        record_at(&p, "Spooler", 3).unwrap();
        assert_eq!(pop_at(&p, "Spooler"), Some(3));
        assert_eq!(pop_at(&p, "Spooler"), Some(2));
        assert_eq!(pop_at(&p, "Spooler"), None);
        assert_eq!(pop_at(&p, "DiagTrack"), Some(3));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn labels_cover_every_known_type() {
        for s in 0..=4u8 {
            assert!(!label(s).is_empty());
        }
        assert_eq!(label(UNKNOWN), "—");
        assert!(set_start("x", 9).is_err());
    }
}
