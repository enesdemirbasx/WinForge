//! The manager panel (1.5): the same window after the install, now for managing. Every component shows its real state
//! (running, stopped, installed, disabled, not installed), one click turns it off (Windows parts come back, files and
//! processes go, the choice is remembered) or on again (installed from this exe), and the action history lists what
//! was done, with a retry for the entries that had failures.
use super::*;
use super::groups::is_daemon;
use super::manage_words::{action_word, title_of, word};

pub(crate) const ID_MG_TOGGLE: usize = 300; // + plugin index: turn a component on or off
pub(crate) const ID_MG_RETRY: usize = 340; // + history slot (0 = newest): retry the failed items of an entry
const SLOTS: usize = 4; // history entries shown

thread_local! { pub(crate) static MANAGE_OPEN: Cell<bool> = const { Cell::new(false) }; }
static HIST: Mutex<Vec<history::Record>> = Mutex::new(Vec::new());

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The exe a component keeps running while it is installed. Tools that only run when opened have none and read "Installed".
fn daemon_exe(name: &str) -> Option<&'static str> {
    match name {
        "topbar" => Some("topbar.exe"),
        "rust-search" => Some("rs-launcher.exe"),
        "rtaskmgr-win32" => Some("rtaskmgr-win32.exe"),
        "rust-explorer" => Some("rust-explorer.exe"),
        _ => None,
    }
}

pub(crate) fn running(i: usize) -> bool {
    daemon_exe(PLUGINS[i].name).is_some_and(|e| !winforge_common::proc::pids(e).is_empty())
}

fn is_daemon_row(i: usize) -> bool { is_daemon(PLUGINS[i].name) && daemon_exe(PLUGINS[i].name).is_some() }

/// The word on an installed card: Disabled, Running / Stopped for a component with a process of its own, else the page's word.
pub(crate) fn card_word(i: usize, here: &'static str) -> (&'static str, bool) {
    if !enabled(i) { return (word("disabled"), false); }
    if is_daemon_row(i) { (if running(i) { word("running") } else { word("stopped") }, false) } else { (here, false) }
}

pub(crate) fn disabled_word() -> &'static str { word("disabled") }

fn row_word(i: usize) -> &'static str {
    if INSTALLED[i].load(Relaxed) {
        card_word(i, word("installed")).0
    } else if prefs::is_enabled(&prefs_path(), PLUGINS[i].name) {
        word("not_installed")
    } else {
        word("disabled")
    }
}

/// The job: off = Windows parts back, files and processes gone, choice remembered in prefs.txt; on = installed from this exe.
fn enable_component(i: usize) -> Result<String, String> {
    let (name, title) = (PLUGINS[i].name, PLUGINS[i].title.get());
    let r = install_plugin(i);
    let ok = r.is_ok();
    if ok {
        let _ = prefs::set_enabled(&prefs_path(), name, true);
    }
    let err = r.as_ref().err().cloned().unwrap_or_default();
    save_history(now(), "enable", vec![history::Item { name: name.into(), install: true, ok, err: err.clone() }]);
    r.map(|_| tf!("Включено: {title}", "Enabled: {title}", ar: "تم التفعيل: {title}", ja: "有効にしました: {title}", pt: "Ativado: {title}", zh: "已启用：{title}", es: "Activado: {title}", de: "Aktiviert: {title}", fr: "Activé : {title}", tr: "Etkinleştirildi: {title}", tw: "已啟用：{title}", uk: "Увімкнено: {title}", pl: "Włączono: {title}")).map_err(|e| format!("{title}: {e}"))
}

fn disable_component(i: usize) -> Result<String, String> {
    let (name, title) = (PLUGINS[i].name, PLUGINS[i].title.get());
    let p = prefs_path();
    let _ = prefs::set_enabled(&p, name, false);
    let mut steps = Vec::new();
    // rust-explorer needs the bar's taskbar: remove it first, as swapping the shell does (#324)
    if name == "topbar" && let Some(rx) = rows().find(|&j| PLUGINS[j].name == RUST_EXPLORER) && INSTALLED[rx].load(Relaxed) {
        steps.push(rx);
    }
    steps.push(i);
    let mut items = Vec::new();
    let mut failed = None;
    for j in steps {
        let r = uninstall_plugin(j);
        if let Err(e) = &r {
            failed = Some(format!("{}: {e}", PLUGINS[j].title.get()));
        }
        items.push(history::Item { name: PLUGINS[j].name.into(), install: false, ok: r.is_ok(), err: r.err().unwrap_or_default() });
    }
    if failed.is_some() {
        let _ = prefs::set_enabled(&p, name, true); // still on the system: keep it enabled
    }
    save_history(now(), "disable", items);
    match failed {
        Some(e) => Err(e),
        None => Ok(tf!("Отключено: {title}", "Disabled: {title}", ar: "تم التعطيل: {title}", ja: "無効にしました: {title}", pt: "Desativado: {title}", zh: "已禁用：{title}", es: "Desactivado: {title}", de: "Deaktiviert: {title}", fr: "Désactivé : {title}", tr: "Devre dışı bırakıldı: {title}", tw: "已停用：{title}", uk: "Вимкнено: {title}", pl: "Wyłączono: {title}")),
    }
}

/// Turns a component on or off off the UI thread. The page stays where it is (the panel stays open).
pub(crate) fn toggle(hwnd: HWND, i: usize) {
    if locked(i) || BUSY.swap(true, Relaxed) {
        return;
    }
    let on = !(INSTALLED[i].load(Relaxed) && enabled(i));
    let h = hwnd as isize;
    JOB.store(i, Relaxed);
    HOVER.set(None);
    thread::spawn(move || {
        *MSG.lock().unwrap() = match if on { enable_component(i) } else { disable_component(i) } {
            Ok(m) => (m, true),
            Err(e) => (tf!("Ошибка: {e}", "Error: {e}", ar: "خطأ: {e}", ja: "エラー: {e}", pt: "Erro: {e}", zh: "错误：{e}", es: "Error: {e}", de: "Fehler: {e}", fr: "Erreur : {e}", tr: "Hata: {e}", tw: "錯誤：{e}", uk: "Помилка: {e}", pl: "Błąd: {e}"), false),
        };
        refresh();
        wt_sync_installed_from_disk();
        *HIST.lock().unwrap() = history::load(&history_path());
        BUSY.store(false, Relaxed);
        unsafe { InvalidateRect(h as HWND, null(), 0) };
    });
}

/// The steps of a retry: failed items of history entry `k` (0 = newest), in the order they ran.
fn retry_steps(k: usize) -> Vec<(usize, bool)> {
    let hist = HIST.lock().unwrap();
    let Some(rec) = hist.iter().rev().nth(k) else { return Vec::new() };
    rec.items
        .iter()
        .filter(|it| !it.ok)
        .filter_map(|it| Some((PLUGINS.iter().position(|p| p.name == it.name)?, it.install)))
        .collect()
}

pub(crate) unsafe fn open_manage(hwnd: HWND) {
    *HIST.lock().unwrap() = history::load(&history_path());
    MSG.lock().unwrap().0.clear();
    UPD_OPEN.set(false);
    MANAGE_OPEN.set(true);
    HOVER.set(None);
    InvalidateRect(hwnd, null(), 0);
}

pub(crate) unsafe fn close_manage(hwnd: HWND) {
    MANAGE_OPEN.set(false);
    HOVER.set(None);
    InvalidateRect(hwnd, null(), 0);
}

pub(crate) unsafe fn close_manage_if_outside(hwnd: HWND, lp: isize) {
    let (x, y) = ((lp & 0xFFFF) as i16 as f32, ((lp >> 16) & 0xFFFF) as i16 as f32);
    let mut rc: RECT = zeroed();
    let s = scale();
    GetClientRect(hwnd, &mut rc);
    let d = manage_boxes(rc.right as f32 / s).0;
    if x < d[0] * s || x > d[2] * s || y < d[1] * s || y > d[3] * s {
        close_manage(hwnd);
    }
}

// ---------- boxes ----------

/// "Manage…" in the footer, right of "Shortcuts…".
pub(crate) fn manage_box() -> Box4 {
    [PAD + 350.0, LINK_T, PAD + 440.0, LINK_T + LINK_H]
}

pub(crate) fn manage_boxes(w: f32) -> (Box4, Box4, Box4) { panel_boxes(w, 440.0) }

fn row_box(w: f32, n: usize) -> Box4 {
    let d = manage_boxes(w).0;
    let y = d[1] + 92.0 + n as f32 * 22.0;
    [d[0] + 24.0, y, d[0] + 300.0, y + 20.0]
}

fn toggle_box(w: f32, n: usize) -> Box4 {
    let b = row_box(w, n);
    [b[2] - 84.0, b[1] + 1.0, b[2], b[3] - 1.0]
}

fn rec_y(w: f32, k: usize) -> f32 { manage_boxes(w).0[1] + 92.0 + k as f32 * 66.0 }

fn retry_box(w: f32, k: usize) -> Box4 {
    let d = manage_boxes(w).0;
    let y = rec_y(w, k) + 38.0;
    [d[0] + 320.0, y, d[0] + 430.0, y + 20.0]
}

pub(crate) fn hit_manage(w: f32, inside: impl Fn(Box4) -> bool) -> Option<usize> {
    let (_, _, cancel) = manage_boxes(w);
    if inside(cancel) {
        return Some(ID_CANCEL);
    }
    if inside(updates_box(w)) {
        return Some(ID_OPEN_UPDATES);
    }
    for (n, i) in rows().enumerate() {
        if !locked(i) && inside(toggle_box(w, n)) {
            return Some(ID_MG_TOGGLE + i);
        }
    }
    (0..SLOTS).find(|&k| inside(retry_box(w, k)) && !retry_steps(k).is_empty()).map(|k| ID_MG_RETRY + k)
}

pub(crate) unsafe fn click_manage(hwnd: HWND, id: usize) {
    if BUSY.load(Relaxed) {
        return;
    }
    if id == ID_CANCEL {
        return close_manage(hwnd);
    }
    if id == ID_OPEN_UPDATES {
        return open_updates(hwnd);
    }
    if let Some(i) = id.checked_sub(ID_MG_TOGGLE).filter(|&i| i < PLUGINS.len()) {
        return toggle(hwnd, i);
    }
    if let Some(k) = id.checked_sub(ID_MG_RETRY) {
        let steps = retry_steps(k);
        if steps.is_empty() {
            return;
        }
        MANAGE_OPEN.set(false);
        let h = hwnd as isize;
        start(hwnd, STARTING, move || apply_steps(h, steps, false));
    }
}

// ---------- painting ----------

pub(crate) unsafe fn chip(ui: &Ui, b: Box4, label: &str, hot: bool, on: bool, dim: bool) {
    let fill = if dim { rgb(44, 44, 46) } else if hot { lerp(rgb(56, 56, 58), ACCENT, 0.4) } else { rgb(56, 56, 58) };
    let line = if dim { rgb(44, 44, 46) } else if on { ACCENT } else { BORDER };
    ui.round(b, 3.0, fill, line);
    ui.text(label, b, 11.0, 600, if dim { DIM } else { TEXT }, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
}

pub(crate) unsafe fn paint_manage(ui: &Ui, w: f32, hover: Option<usize>) {
    let (d, _, cancel) = manage_boxes(w);
    let hot = |id: usize| hover == Some(id);
    let left = DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS;
    ui.round(d, 4.0, PANEL, BORDER);
    ui.shape([d[0], d[1], d[2], d[1] + 3.0], 0.0, argb(ACCENT, 255));
    ui.text(t!("Менеджер WinForge", "WinForge Manager", ar: "مدير WinForge", ja: "WinForge マネージャー", pt: "Gerenciador WinForge", zh: "WinForge 管理器", es: "Administrador de WinForge", de: "WinForge-Verwaltung", fr: "Gestionnaire WinForge", tr: "WinForge Yöneticisi", tw: "WinForge 管理員", uk: "Менеджер WinForge", pl: "Menedżer WinForge"), [d[0] + 24.0, d[1] + 20.0, d[2] - 24.0, d[1] + 46.0], 16.0, 600, TEXT, left);
    let (msg, ok) = MSG.lock().unwrap().clone();
    let hint = t!("Включайте и отключайте компоненты здесь; справа — что уже было сделано.", "Turn components on or off here; on the right is what has been done.", ar: "شغّل المكونات أو أوقفها من هنا؛ وعلى اليمين ما تم إنجازه.", ja: "ここでコンポーネントの有効・無効を切り替えられます。右側にこれまでの操作があります。", pt: "Ative ou desative componentes aqui; à direita está o que já foi feito.", zh: "在此开启或关闭组件；右侧是已完成的操作。", es: "Activa o desactiva componentes aquí; a la derecha está lo que ya se hizo.", de: "Komponenten hier ein- oder ausschalten; rechts steht, was bereits getan wurde.", fr: "Activez ou désactivez les composants ici ; à droite, ce qui a déjà été fait.", tr: "Bileşenleri buradan açıp kapatın; sağda şimdiye kadar yapılanlar var.", tw: "在此開啟或關閉元件；右側是已完成的作業。", uk: "Вмикайте й вимикайте компоненти тут; праворуч — що вже було зроблено.", pl: "Włączaj i wyłączaj komponenty tutaj; po prawej — co już zrobiono.");
    let (sub, fg) = if msg.is_empty() { (hint.to_string(), DIM) } else { (msg, if ok { LIT } else { rgb(255, 138, 128) }) };
    ui.text(&sub, [d[0] + 24.0, d[1] + 46.0, d[2] - 24.0, d[1] + 68.0], 12.0, 400, fg, left);

    ui.text(t!("Компоненты", "Components", ar: "المكونات", ja: "コンポーネント", pt: "Componentes", zh: "组件", es: "Componentes", de: "Komponenten", fr: "Composants", tr: "Bileşenler", tw: "元件", uk: "Компоненти", pl: "Komponenty"), [d[0] + 24.0, d[1] + 70.0, d[0] + 300.0, d[1] + 90.0], 12.0, 600, LIT, left);
    ui.text(t!("Последние действия", "Recent actions", ar: "آخر الإجراءات", ja: "最近の操作", pt: "Ações recentes", zh: "最近操作", es: "Acciones recientes", de: "Letzte Aktionen", fr: "Actions récentes", tr: "Son işlemler", tw: "最近動作", uk: "Останні дії", pl: "Ostatnie działania"), [d[0] + 320.0, d[1] + 70.0, d[2] - 24.0, d[1] + 90.0], 12.0, 600, LIT, left);

    let enable = t!("Включить", "Enable", ar: "تفعيل", ja: "有効にする", pt: "Ativar", zh: "启用", es: "Activar", de: "Aktivieren", fr: "Activer", tr: "Etkinleştir", tw: "啟用", uk: "Увімкнути", pl: "Włącz");
    let disable = t!("Отключить", "Disable", ar: "تعطيل", ja: "無効にする", pt: "Desativar", zh: "禁用", es: "Desactivar", de: "Deaktivieren", fr: "Désactiver", tr: "Devre dışı bırak", tw: "停用", uk: "Вимкнути", pl: "Wyłącz");
    for (n, i) in rows().enumerate() {
        let b = row_box(w, n);
        ui.text(PLUGINS[i].title.get(), [b[0], b[1], b[2] - 156.0, b[3]], 12.0, 500, TEXT, left);
        ui.text(row_word(i), [b[2] - 154.0, b[1], b[2] - 90.0, b[3]], 11.0, 400, DIM, DT_RIGHT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        let on = INSTALLED[i].load(Relaxed) && enabled(i);
        chip(ui, toggle_box(w, n), if on { disable } else { enable }, hot(ID_MG_TOGGLE + i), on, locked(i));
    }

    let hist = HIST.lock().unwrap().clone();
    if hist.is_empty() {
        ui.text(t!("Пока ничего не делалось", "Nothing has been done yet", ar: "لم يُفعل شيء بعد", ja: "まだ何も行われていません", pt: "Nada foi feito ainda", zh: "尚未执行任何操作", es: "Todavía no se ha hecho nada", de: "Bisher wurde nichts getan", fr: "Rien n’a encore été fait", tr: "Henüz bir şey yapılmadı", tw: "尚未執行任何作業", uk: "Поки нічого не робилося", pl: "Jeszcze nic nie zrobiono"), [d[0] + 320.0, d[1] + 92.0, d[2] - 24.0, d[1] + 112.0], 12.0, 400, DIM, left);
    }
    for (k, rec) in hist.iter().rev().take(SLOTS).enumerate() {
        let (x, y) = (d[0] + 320.0, rec_y(w, k));
        let failed = rec.items.iter().filter(|it| !it.ok).count();
        let mut line = format!("{} · {}", rec.id, action_word(&rec.action));
        if rec.rolled_back {
            line.push_str(&format!(" · {}", t!("отменено", "undone", ar: "تم التراجع", ja: "取り消し済み", pt: "desfeito", zh: "已撤销", es: "deshecho", de: "rückgängig", fr: "annulé", tr: "geri alındı", tw: "已復原", uk: "скасовано", pl: "cofnięte")));
        }
        if failed > 0 {
            let n = tf!("ошибок: {failed}", "failed: {failed}", ar: "فشل: {failed}", ja: "失敗: {failed}", pt: "falhas: {failed}", zh: "失败：{failed}", es: "fallos: {failed}", de: "fehlgeschlagen: {failed}", fr: "échecs : {failed}", tr: "başarısız: {failed}", tw: "失敗：{failed}", uk: "помилок: {failed}", pl: "błędów: {failed}");
            line.push_str(&format!(" · {n}"));
        }
        ui.text(&line, [x, y, d[2] - 24.0, y + 18.0], 11.5, 600, if failed > 0 { rgb(255, 138, 128) } else { TEXT }, left);
        let names: Vec<String> = rec
            .items
            .iter()
            .map(|it| format!("{} {}", if it.ok { "\u{2713}" } else { "\u{2717}" }, title_of(&it.name)))
            .collect();
        ui.text(&names.join(", "), [x, y + 18.0, d[2] - 24.0, y + 36.0], 11.0, 400, DIM, left);
        if failed > 0 {
            let label = t!("Повторить", "Retry", ar: "إعادة المحاولة", ja: "再試行", pt: "Tentar de novo", zh: "重试", es: "Reintentar", de: "Erneut versuchen", fr: "Réessayer", tr: "Yeniden dene", tw: "重試", uk: "Повторити", pl: "Ponów");
            chip(ui, retry_box(w, k), label, hot(ID_MG_RETRY + k), false, false);
        }
    }

    let upd = t!("Обновления…", "Updates…", ar: "التحديثات…", ja: "更新…", pt: "Atualizações…", zh: "更新…", es: "Actualizaciones…", de: "Updates…", fr: "Mises à jour…", tr: "Güncellemeler…", tw: "更新…", uk: "Оновлення…", pl: "Aktualizacje…");
    chip(ui, updates_box(w), upd, hot(ID_OPEN_UPDATES), false, false);
    button(ui, cancel, t!("Готово", "Done", ar: "تم", ja: "完了", pt: "Concluído", zh: "完成", es: "Listo", de: "Fertig", fr: "Terminé", tr: "Tamamlandı", tw: "完成", uk: "Готово", pl: "Gotowe"), 0, hot(ID_CANCEL));
}
