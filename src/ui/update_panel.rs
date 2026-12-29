//! Updates panel (M4): check for a newer signed release, update every installed component or only the chosen ones,
//! switch automatic updates, notify-only and the update channel, and read what earlier updates did. Components that
//! are not installed are never touched here. The painting lives in update_view.rs.
use super::*;

pub(crate) const ID_OPEN_UPDATES: usize = 299; // "Updates…" in the manager panel
pub(crate) const ID_MU_BACK: usize = 280;
pub(crate) const ID_MU_CHECK: usize = 281;
pub(crate) const ID_MU_AUTO: usize = 282;
pub(crate) const ID_MU_NOTIFY: usize = 283;
pub(crate) const ID_MU_CHANNEL: usize = 284;
pub(crate) const ID_MU_PICK: usize = 285; // + plugin index: tick an installed component for "Update selected"
pub(crate) const ID_MU_ALL: usize = 297;
pub(crate) const ID_MU_SEL: usize = 298;

const PANEL_H: f32 = 520.0;
pub(crate) const H_SLOTS: usize = 6;

thread_local! { pub(crate) static UPD_OPEN: Cell<bool> = const { Cell::new(false) }; }
pub(crate) static LATEST: Mutex<Option<String>> = Mutex::new(None);
pub(crate) static UPD_HIST: Mutex<Vec<update::UpdateLog>> = Mutex::new(Vec::new());
pub(crate) static UPD_PICK: [AtomicBool; PLUGINS.len()] = [const { AtomicBool::new(false) }; PLUGINS.len()];

pub(crate) fn update_boxes(w: f32) -> (Box4, Box4, Box4) { panel_boxes(w, PANEL_H) }

pub(crate) fn done_box(w: f32) -> Box4 {
    let d = update_boxes(w).0;
    let bt = d[3] - 20.0 - BTN_H;
    [d[0] + 20.0, bt, d[0] + 20.0 + BTN_W, bt + BTN_H]
}

/// "Updates…" in the manager panel, right of its title.
pub(crate) fn updates_box(w: f32) -> Box4 {
    let d = manage_boxes(w).0;
    [d[2] - 144.0, d[1] + 20.0, d[2] - 24.0, d[1] + 46.0]
}

pub(crate) fn check_box(w: f32) -> Box4 {
    let d = update_boxes(w).0;
    [d[0] + 24.0, d[1] + 92.0, d[0] + 144.0, d[1] + 118.0]
}

pub(crate) fn auto_box(w: f32) -> Box4 {
    let d = update_boxes(w).0;
    [d[0] + 24.0, d[1] + 126.0, d[0] + 204.0, d[1] + 152.0]
}

pub(crate) fn notify_box(w: f32) -> Box4 {
    let d = update_boxes(w).0;
    [d[0] + 212.0, d[1] + 126.0, d[0] + 392.0, d[1] + 152.0]
}

pub(crate) fn channel_box(w: f32) -> Box4 {
    let d = update_boxes(w).0;
    [d[0] + 400.0, d[1] + 126.0, d[0] + 580.0, d[1] + 152.0]
}

pub(crate) fn pick_row(w: f32, n: usize) -> Box4 {
    let d = update_boxes(w).0;
    let y = d[1] + 186.0 + n as f32 * 21.0;
    [d[0] + 24.0, y, d[0] + 320.0, y + 19.0]
}

pub(crate) fn hist_y(w: f32, k: usize) -> f32 { update_boxes(w).0[1] + 186.0 + k as f32 * 42.0 }

/// The installed components (in page order) with their row number on the left list.
pub(crate) fn installed_rows() -> Vec<(usize, usize)> {
    rows().filter(|&i| INSTALLED[i].load(Relaxed)).enumerate().collect()
}

pub(crate) unsafe fn open_updates(hwnd: HWND) {
    *LATEST.lock().unwrap() = update::NEWER.lock().unwrap().clone();
    *UPD_HIST.lock().unwrap() = update::load_history(&update::history_file());
    MSG.lock().unwrap().0.clear();
    UPD_OPEN.set(true);
    HOVER.set(None);
    InvalidateRect(hwnd, null(), 0);
}

pub(crate) unsafe fn close_updates(hwnd: HWND) {
    UPD_OPEN.set(false);
    HOVER.set(None);
    InvalidateRect(hwnd, null(), 0);
}

pub(crate) unsafe fn close_updates_if_outside(hwnd: HWND, lp: isize) {
    let (x, y) = ((lp & 0xFFFF) as i16 as f32, ((lp >> 16) & 0xFFFF) as i16 as f32);
    let mut rc: RECT = zeroed();
    let s = scale();
    GetClientRect(hwnd, &mut rc);
    let d = update_boxes(rc.right as f32 / s).0;
    if x < d[0] * s || x > d[2] * s || y < d[1] * s || y > d[3] * s {
        close_updates(hwnd);
    }
}

pub(crate) fn hit_update_panel(w: f32, inside: impl Fn(Box4) -> bool) -> Option<usize> {
    let (_, sel, all) = update_boxes(w);
    if inside(done_box(w)) {
        return Some(ID_MU_BACK);
    }
    if inside(sel) {
        return Some(ID_MU_SEL);
    }
    if inside(all) {
        return Some(ID_MU_ALL);
    }
    for (b, id) in [(check_box(w), ID_MU_CHECK), (auto_box(w), ID_MU_AUTO), (notify_box(w), ID_MU_NOTIFY), (channel_box(w), ID_MU_CHANNEL)] {
        if inside(b) {
            return Some(id);
        }
    }
    installed_rows().into_iter().find_map(|(n, i)| inside(pick_row(w, n)).then_some(ID_MU_PICK + i))
}

fn outcome(r: Result<String, String>) -> (String, bool) {
    match r {
        Ok(m) => (m, true),
        Err(e) => (tf!("Ошибка: {e}", "Error: {e}", ar: "خطأ: {e}", ja: "エラー: {e}", pt: "Erro: {e}", zh: "错误：{e}", es: "Error: {e}", de: "Fehler: {e}", fr: "Erreur : {e}", tr: "Hata: {e}", tw: "錯誤：{e}", uk: "Помилка: {e}", pl: "Błąd: {e}"), false),
    }
}

/// Runs an update job off the UI thread; the panel stays open and its status line shows the answer.
unsafe fn launch(hwnd: HWND, job: impl FnOnce() -> Result<String, String> + Send + 'static) {
    if BUSY.swap(true, Relaxed) {
        return;
    }
    HOVER.set(None);
    let h = hwnd as isize;
    thread::spawn(move || {
        *MSG.lock().unwrap() = outcome(job());
        *UPD_HIST.lock().unwrap() = update::load_history(&update::history_file());
        BUSY.store(false, Relaxed);
        unsafe { InvalidateRect(h as HWND, null(), 0) };
    });
}

fn say(r: Result<String, String>) {
    *MSG.lock().unwrap() = outcome(r);
}

pub(crate) unsafe fn click_update_panel(hwnd: HWND, id: usize) {
    if BUSY.load(Relaxed) {
        return;
    }
    let repaint = || InvalidateRect(hwnd, null(), 0);
    match id {
        ID_MU_BACK => close_updates(hwnd),
        ID_MU_CHECK => {
            *MSG.lock().unwrap() = (t!("Проверка обновлений…", "Checking for updates…", ar: "جارٍ التحقق من التحديثات…", ja: "更新を確認しています…", pt: "Verificando atualizações…", zh: "正在检查更新…", es: "Buscando actualizaciones…", de: "Suche nach Updates…", fr: "Recherche de mises à jour…", tr: "Güncellemeler denetleniyor…", tw: "正在檢查更新…", uk: "Перевірка оновлень…", pl: "Sprawdzanie aktualizacji…").into(), true);
            repaint();
            if BUSY.swap(true, Relaxed) {
                return;
            }
            HOVER.set(None);
            let h = hwnd as isize;
            thread::spawn(move || {
                let (latest, msg) = match update::probe_latest() {
                    Ok(Some(v)) => {
                        let m = tf!("Доступна новая версия: {v}", "New version available: {v}", ar: "يتوفر إصدار جديد: {v}", ja: "新しいバージョンがあります: {v}", pt: "Nova versão disponível: {v}", zh: "有新版本可用：{v}", es: "Nueva versión disponible: {v}", de: "Neue Version verfügbar: {v}", fr: "Nouvelle version disponible : {v}", tr: "Yeni sürüm mevcut: {v}", tw: "有新版本可用：{v}", uk: "Доступна нова версія: {v}", pl: "Dostępna nowa wersja: {v}");
                        (Some(v), (m, true))
                    }
                    Ok(None) => (None, (t!("Обновлений нет: установлена последняя версия", "No updates: the newest version is installed", ar: "لا توجد تحديثات: الإصدار الأحدث مثبّت", ja: "更新はありません: 最新バージョンがインストールされています", pt: "Sem atualizações: a versão mais recente está instalada", zh: "没有更新：已安装最新版本", es: "Sin actualizaciones: está instalada la versión más reciente", de: "Keine Updates: die neueste Version ist installiert", fr: "Aucune mise à jour : la dernière version est installée", tr: "Güncelleme yok: en yeni sürüm yüklü", tw: "沒有更新：已安裝最新版本", uk: "Оновлень немає: встановлено найновішу версію", pl: "Brak aktualizacji: zainstalowana jest najnowsza wersja").into(), true)),
                    Err(e) => (None, (tf!("Ошибка проверки: {e}", "Check failed: {e}", ar: "فشل التحقق: {e}", ja: "確認に失敗しました: {e}", pt: "Falha na verificação: {e}", zh: "检查失败：{e}", es: "Error al buscar: {e}", de: "Suche fehlgeschlagen: {e}", fr: "Échec de la recherche : {e}", tr: "Denetim başarısız: {e}", tw: "檢查失敗：{e}", uk: "Помилка перевірки: {e}", pl: "Sprawdzanie nie powiodło się: {e}"), false)),
                };
                *update::NEWER.lock().unwrap() = latest.clone();
                *LATEST.lock().unwrap() = latest;
                *MSG.lock().unwrap() = msg;
                *UPD_HIST.lock().unwrap() = update::load_history(&update::history_file());
                BUSY.store(false, Relaxed);
                unsafe { InvalidateRect(h as HWND, null(), 0) };
            });
        }
        ID_MU_AUTO => {
            say(update::set_autoupdate(!i18n::install::autoupdate_enabled()));
            repaint();
        }
        ID_MU_NOTIFY => {
            say(update::set_notify_only(!i18n::install::notify_only_enabled()));
            repaint();
        }
        ID_MU_CHANNEL => {
            say(update::set_update_channel(update::update_channel() != "developer"));
            repaint();
        }
        ID_MU_ALL | ID_MU_SEL => {
            let names: Vec<&'static str> = installed_rows().into_iter().filter(|&(_, i)| UPD_PICK[i].load(Relaxed)).map(|(_, i)| PLUGINS[i].name).collect();
            if id == ID_MU_SEL && names.is_empty() {
                *MSG.lock().unwrap() = (t!("Отметьте хотя бы один установленный компонент", "Tick at least one installed component", ar: "حدّد مكونًا مثبّتًا واحدًا على الأقل", ja: "インストール済みコンポーネントを 1 つ以上選んでください", pt: "Marque pelo menos um componente instalado", zh: "请至少勾选一个已安装的组件", es: "Marca al menos un componente instalado", de: "Wähle mindestens eine installierte Komponente aus", fr: "Cochez au moins un composant installé", tr: "En az bir yüklü bileşen işaretleyin", tw: "請至少勾選一個已安裝的元件", uk: "Позначте принаймні один встановлений компонент", pl: "Zaznacz co najmniej jeden zainstalowany komponent").into(), false);
                repaint();
                return;
            }
            let Some(v) = LATEST.lock().unwrap().clone() else {
                *MSG.lock().unwrap() = (t!("Сначала проверьте обновления", "Check for updates first", ar: "تحقق من التحديثات أولًا", ja: "先に更新を確認してください", pt: "Verifique atualizações primeiro", zh: "请先检查更新", es: "Busca actualizaciones primero", de: "Zuerst nach Updates suchen", fr: "Recherchez d'abord les mises à jour", tr: "Önce güncellemeleri denetleyin", tw: "請先檢查更新", uk: "Спочатку перевірте оновлення", pl: "Najpierw sprawdź aktualizacje").into(), false);
                repaint();
                return;
            };
            launch(hwnd, move || {
                if id == ID_MU_SEL { update::autoupdate_selected(Some(&v), &names) } else { update::autoupdate(Some(&v)) }
            });
        }
        i if i >= ID_MU_PICK && i < ID_MU_PICK + PLUGINS.len() => {
            let i = i - ID_MU_PICK;
            if INSTALLED[i].load(Relaxed) {
                UPD_PICK[i].fetch_xor(true, Relaxed);
            }
            repaint();
        }
        _ => {}
    }
}
