//! «Очистка» в центре производительности: список удаляемых элементов и выбранная пользователем часть.
//! Всё идёт через плагин purge.exe (`--items`, `--only`, `--apply`); без отметки и явного подтверждения ничего не удаляется.
use std::collections::HashSet;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Mutex, MutexGuard};

/// Вид найденного элемента.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Installed,
    Provisioned,
    Both,
    Task,
    OneDrive,
    Edge,
}

/// Один элемент списка очистки. `key` — та же запись, что понимает `purge.exe --only`.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub key: String,
    pub kind: Kind,
    pub name: String,
    pub in_use: bool,
    pub path: String,
}

#[derive(Default, Clone)]
pub struct State {
    pub items: Vec<Item>,
    pub sel: HashSet<String>,
    pub busy: bool,
    pub scanned: bool,
    pub error: Option<String>,
    pub dry: Option<String>,
    pub notice: Option<String>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);
static DONE: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn lock() -> MutexGuard<'static, Option<State>> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn note(msg: String) {
    DONE.lock().unwrap_or_else(|e| e.into_inner()).push(msg);
}

pub fn take_done() -> Vec<String> {
    std::mem::take(&mut *DONE.lock().unwrap_or_else(|e| e.into_inner()))
}

#[cfg(test)]
pub(super) fn test_lock() -> MutexGuard<'static, Option<State>> {
    lock()
}

pub fn snapshot() -> State {
    lock().get_or_insert_with(State::default).clone()
}

pub fn is_selected(key: &str) -> bool {
    lock().as_ref().is_some_and(|s| s.sel.contains(key))
}

pub fn toggle(key: &str) {
    let mut g = lock();
    let st = g.get_or_insert_with(State::default);
    if !st.sel.remove(key) {
        st.sel.insert(key.to_string());
    }
}

fn keys_of(st: &State) -> Vec<String> {
    st.items.iter().filter(|i| st.sel.contains(&i.key)).map(|i| i.key.clone()).collect()
}

#[cfg(test)] // only the tests read the selection back; the UI asks `snapshot()`/`is_selected`
pub fn selected_keys() -> Vec<String> {
    lock().as_ref().map(keys_of).unwrap_or_default()
}

/// purge.exe: в папке программы или рядом с этим exe.
pub fn purge_exe() -> Option<PathBuf> {
    let pf = std::env::var_os("ProgramFiles").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Program Files"));
    let near = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join("purge.exe")));
    [Some(pf.join(r"purge\purge.exe")), near].into_iter().flatten().find(|p| p.is_file())
}

fn exe_or_err() -> Result<PathBuf, String> {
    purge_exe().ok_or_else(|| t!("Не найден purge.exe: установите плагин «Очистка»", "purge.exe not found: install the Purge plugin", ar: "لم يُعثر على purge.exe: ثبّت إضافة «التنظيف»", ja: "purge.exe が見つかりません: 「クリーンアップ」プラグインをインストールしてください", pt: "purge.exe não encontrado: instale o plugin Limpeza", zh: "未找到 purge.exe：请安装“清理”插件", es: "no se encontró purge.exe: instala el complemento Limpieza", de: "purge.exe nicht gefunden: bitte das Plugin „Bereinigung“ installieren", fr: "purge.exe introuvable : installez le plugin Nettoyage", tr: "purge.exe bulunamadı: Temizlik eklentisini yükleyin", tw: "找不到 purge.exe：請安裝「清理」外掛程式", uk: "не знайдено purge.exe: встановіть плагін «Очищення»", pl: "nie znaleziono purge.exe: zainstaluj wtyczkę „Czyszczenie”").to_string())
}

fn busy_err() -> String {
    t!("Очистка уже выполняется", "Purge is already running", ar: "التنظيف قيد التنفيذ بالفعل", ja: "クリーンアップはすでに実行中です", pt: "A limpeza já está em andamento", zh: "清理已在进行中", es: "La limpieza ya está en curso", de: "Die Bereinigung läuft bereits", fr: "Le nettoyage est déjà en cours", tr: "Temizlik zaten sürüyor", tw: "清理已在進行中", uk: "Очищення вже виконується", pl: "Czyszczenie już trwa").to_string()
}

fn nothing_err() -> String {
    t!("Ничего не выбрано — отметьте элементы в списке", "Nothing selected — tick the items in the list", ar: "لم يُحدَّد شيء — علّم العناصر في القائمة", ja: "何も選択されていません — 一覧で項目にチェックを付けてください", pt: "Nada selecionado — marque os itens na lista", zh: "未选择任何项目——请在列表中勾选", es: "No hay nada seleccionado: marca los elementos de la lista", de: "Nichts ausgewählt – bitte die Einträge in der Liste markieren", fr: "Rien n’est sélectionné — cochez les éléments dans la liste", tr: "Hiçbir şey seçilmedi — listeden öğeleri işaretleyin", tw: "未選取任何項目——請在清單中勾選項目", uk: "Нічого не вибрано — позначте елементи у списку", pl: "Nic nie wybrano — zaznacz elementy na liście").to_string()
}

/// Строки вывода `--items` в элементы списка. Неизвестные строки пропускаются.
pub fn parse_items(text: &str) -> Vec<Item> {
    let mut out: Vec<Item> = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.trim_end_matches('\r').split('\t').collect();
        match f.as_slice() {
            ["app", kind, name, flag] if !name.is_empty() => {
                let k = if *kind == "provisioned" { Kind::Provisioned } else { Kind::Installed };
                let key = format!("app:{name}");
                if let Some(it) = out.iter_mut().find(|i| i.key == key) {
                    it.kind = Kind::Both;
                    it.in_use |= *flag == "inuse";
                } else {
                    out.push(Item { key, kind: k, name: name.to_string(), in_use: *flag == "inuse", path: String::new() });
                }
            }
            ["task", name] if !name.is_empty() => {
                let short = name.rsplit('\\').next().unwrap_or(name).to_string();
                out.push(Item { key: format!("task:{name}"), kind: Kind::Task, name: short, in_use: false, path: name.to_string() });
            }
            ["onedrive", p] if !p.is_empty() => out.push(Item { key: "onedrive".into(), kind: Kind::OneDrive, name: "OneDrive".into(), in_use: false, path: p.to_string() }),
            ["edge", p] if !p.is_empty() => out.push(Item { key: "edge".into(), kind: Kind::Edge, name: "Microsoft Edge".into(), in_use: false, path: p.to_string() }),
            _ => {}
        }
    }
    out
}

fn run(exe: &PathBuf, args: &[&str]) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    let o = Command::new(exe).args(args).creation_flags(0x0800_0000).output().map_err(|e| e.to_string())?;
    if !o.status.success() {
        let mut err = String::from_utf8_lossy(&o.stderr).trim().to_string();
        if err.is_empty() {
            err = String::from_utf8_lossy(&o.stdout).trim().to_string();
        }
        return Err(if err.is_empty() { format!("exit {}", o.status.code().unwrap_or(-1)) } else { err });
    }
    Ok(String::from_utf8_lossy(&o.stdout).into_owned())
}

/// Отмечает занятость и возвращает `--only`-строку выбранного.
fn begin(need_sel: bool) -> Result<String, String> {
    let mut g = lock();
    let st = g.get_or_insert_with(State::default);
    if st.busy {
        return Err(busy_err());
    }
    let keys = keys_of(st);
    if need_sel && keys.is_empty() {
        return Err(nothing_err());
    }
    st.busy = true;
    st.error = None;
    Ok(keys.join(","))
}

fn fail(e: String) {
    let mut g = lock();
    let st = g.get_or_insert_with(State::default);
    st.busy = false;
    st.error = Some(e.clone());
    drop(g);
    note(e);
}

/// Читает список через `--items`; ничего не меняет.
pub fn scan() -> Result<(), String> {
    let exe = exe_or_err()?;
    begin(false)?;
    std::thread::spawn(move || {
        let r = run(&exe, &["--items"]);
        let Ok(text) = r else { return fail(r.err().unwrap_or_default()) };
        let mut g = lock();
        let st = g.get_or_insert_with(State::default);
        st.busy = false;
        st.items = parse_items(&text);
        let keep: HashSet<String> = st.items.iter().map(|i| i.key.clone()).collect();
        st.sel.retain(|k| keep.contains(k));
        st.scanned = true;
        st.error = None;
        let n = st.items.len();
        drop(g);
        note(tf!("Очистка: найдено элементов — {}", "Purge: {} items found", ar: "التنظيف: عُثر على {} عنصر", ja: "クリーンアップ: {} 件見つかりました", pt: "Limpeza: {} itens encontrados", zh: "清理：找到 {} 个项目", es: "Limpieza: {} elementos encontrados", de: "Bereinigung: {} Einträge gefunden", fr: "Nettoyage : {} éléments trouvés", tr: "Temizlik: {} öğe bulundu", tw: "清理：找到 {} 個項目", uk: "Очищення: знайдено елементів — {}", pl: "Czyszczenie: znaleziono {} elementów", n));
    });
    Ok(())
}

/// Пробный прогон выбранного: показывает, что будет удалено, и ничего не удаляет.
pub fn dry() -> Result<(), String> {
    let exe = exe_or_err()?;
    let only = begin(true)?;
    lock().get_or_insert_with(State::default).dry = None;
    std::thread::spawn(move || {
        let r = run(&exe, &["--only", &only]);
        let Ok(text) = r else { return fail(r.err().unwrap_or_default()) };
        let mut g = lock();
        let st = g.get_or_insert_with(State::default);
        st.busy = false;
        st.dry = Some(text.trim().to_string());
        st.error = None;
        drop(g);
        note(t!("Очистка: пробный запуск выполнен — ничего не удалено", "Purge: dry run finished — nothing was removed", ar: "التنظيف: اكتمل التشغيل التجريبي — لم يُزل شيء", ja: "クリーンアップ: 試実行が完了しました — 何も削除されていません", pt: "Limpeza: simulação concluída — nada foi removido", zh: "清理：试运行已完成——未移除任何内容", es: "Limpieza: simulación terminada: no se quitó nada", de: "Bereinigung: Testlauf abgeschlossen – nichts wurde entfernt", fr: "Nettoyage : simulation terminée — rien n’a supprimé", tr: "Temizlik: deneme tamamlandı — hiçbir şey kaldırılmadı", tw: "清理：試執行完成——未移除任何項目", uk: "Очищення: пробний запуск виконано — нічого не видалено", pl: "Czyszczenie: próba na sucho zakończona — nic nie usunięto").to_string());
    });
    Ok(())
}

/// Удаляет только отмеченное (`--apply --only`). Подтверждение спрашивает вызывающий.
pub fn apply() -> Result<(), String> {
    let exe = exe_or_err()?;
    let only = begin(true)?;
    lock().get_or_insert_with(State::default).notice = None;
    std::thread::spawn(move || {
        let r = run(&exe, &["--apply", "--only", &only]);
        let Ok(text) = r else { return fail(r.err().unwrap_or_default()) };
        let rescan = run(&exe, &["--items"]).ok();
        let last = text.lines().map(str::trim).rfind(|l| !l.is_empty()).unwrap_or("").to_string();
        let mut g = lock();
        let st = g.get_or_insert_with(State::default);
        st.busy = false;
        st.error = None;
        st.notice = Some(last.clone());
        st.dry = None;
        st.sel.clear();
        if let Some(list) = rescan {
            st.items = parse_items(&list);
            st.scanned = true;
        }
        drop(g);
        if !last.is_empty() {
            note(last);
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_items_merges_apps_and_skips_empty() {
        let text = "app\tinstalled\tMicrosoft.BingNews\tjunk\r\napp\tprovisioned\tMicrosoft.BingNews\tinuse\napp\tprovisioned\tMicrosoft.ZuneMusic\tjunk\ntask\t\\Microsoft\\Windows\\Customer Experience\\Consolidator\nonedrive\t\nedge\tC:\\x\\setup.exe\nbad line\n";
        let items = parse_items(text);
        assert_eq!(items.len(), 4);
        assert_eq!(items[0].key, "app:Microsoft.BingNews");
        assert_eq!(items[0].kind, Kind::Both);
        assert!(items[0].in_use);
        assert_eq!(items[1].kind, Kind::Provisioned);
        assert!(!items[1].in_use);
        assert_eq!(items[2].key, "task:\\Microsoft\\Windows\\Customer Experience\\Consolidator");
        assert_eq!(items[2].name, "Consolidator");
        assert_eq!(items[2].path, "\\Microsoft\\Windows\\Customer Experience\\Consolidator");
        assert_eq!(items[3].key, "edge");
        assert_eq!(items[3].path, "C:\\x\\setup.exe");
    }

    #[test]
    fn toggle_and_selected_keys_follow_item_order() {
        {
            let mut g = lock();
            *g = Some(State {
                items: parse_items("app\tinstalled\tA\tjunk\napp\tinstalled\tB\tjunk\nedge\tC:\\e.exe\n"),
                ..Default::default()
            });
        }
        toggle("edge");
        toggle("app:B");
        assert!(is_selected("app:B") && !is_selected("app:A"));
        assert_eq!(selected_keys(), ["app:B", "edge"]);
        toggle("app:B");
        assert_eq!(selected_keys(), ["edge"]);
        *lock() = None;
    }
}
