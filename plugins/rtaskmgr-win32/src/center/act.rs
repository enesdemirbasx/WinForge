//! Действия центра производительности: замеры «до/после», применение и откат профилей.
use crate::boost;
use std::sync::Mutex;
use std::time::Duration;
use winforge_common::perf::{
    compare::{self, Change},
    measure,
    metric::Snapshot,
    profile::{self, ProfileId},
    store, trigger,
};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Default, Clone)]
pub struct Measured {
    pub measuring: bool,
    pub before: Option<Snapshot>,
    pub after: Option<Snapshot>,
    pub error: Option<String>,
}

static STATE: Mutex<Option<Measured>> = Mutex::new(None);

fn lock() -> std::sync::MutexGuard<'static, Option<Measured>> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn load_from_disk() -> Measured {
    let mut before: Option<Snapshot> = None;
    let mut after: Option<Snapshot> = None;
    if let Ok(rd) = std::fs::read_dir(store::dir()) {
        for entry in rd.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Some((is_after, _)) = store::parse_name(&name) else { continue };
            let Ok(text) = std::fs::read_to_string(entry.path()) else { continue };
            let Some(snap) = Snapshot::decode(&text) else { continue };
            if is_after {
                if after.as_ref().is_none_or(|s| snap.ts >= s.ts) {
                    after = Some(snap);
                }
            } else if before.as_ref().is_none_or(|s| snap.ts >= s.ts) {
                before = Some(snap);
            }
        }
    }
    // «после» старше сохранённой базовой точки к ней не относится
    if let (Some(b), Some(a)) = (&before, &after) {
        if a.ts < b.ts {
            after = None;
        }
    }
    Measured { measuring: false, before, after, error: None }
}

pub fn measured() -> Measured {
    let mut g = lock();
    if g.is_none() {
        *g = Some(load_from_disk());
    }
    g.clone().unwrap_or_default()
}

fn store_state(m: &mut Measured, snap: Snapshot) {
    if m.before.is_some() && m.after.is_some() {
        m.after = None;
        match store::save_before(&snap) {
            Ok(_) => m.before = Some(snap),
            Err(e) => m.error = Some(e.to_string()),
        }
        return;
    }
    if m.before.is_some() {
        match store::save_after(&snap) {
            Ok(_) => m.after = Some(snap),
            Err(e) => m.error = Some(e.to_string()),
        }
        return;
    }
    match store::save_before(&snap) {
        Ok(_) => m.before = Some(snap),
        Err(e) => m.error = Some(e.to_string()),
    }
}

pub fn start_measure() -> Result<(), String> {
    {
        let mut g = lock();
        let st = g.get_or_insert_with(load_from_disk);
        if st.measuring {
            return Err(t!("Измерение уже идёт", "A measurement is already running", ar: "القياس جارٍ بالفعل", ja: "測定はすでに実行中です", pt: "Uma medição já está em andamento", zh: "测量已在进行中", es: "Ya hay una medición en curso", de: "Eine Messung läuft bereits", fr: "Une mesure est déjà en cours", tr: "Ölçüm zaten sürüyor", tw: "測量已在進行中", uk: "Вимірювання вже триває", pl: "Pomiar już trwa").to_string());
        }
        st.measuring = true;
        st.error = None;
    }
    std::thread::spawn(|| {
        let snap = measure::take(Duration::from_millis(1500));
        let mut g = lock();
        let st = g.get_or_insert_with(Measured::default);
        store_state(st, snap);
        st.measuring = false;
    });
    Ok(())
}

pub fn changes() -> Vec<Change> {
    let m = measured();
    match (m.before, m.after) {
        (Some(b), Some(a)) => compare::compare(&b, &a),
        _ => vec![],
    }
}

fn ids_of(settings: &profile::Settings, id: ProfileId) -> Vec<boost::Id> {
    profile::actions_of(settings, id).iter().filter_map(|k| boost::Id::from_key(k)).collect()
}

pub fn apply_profile(pid: ProfileId, is_admin: bool) -> Result<(), String> {
    let mut settings = profile::load();
    let old = settings.clone();
    let want = ids_of(&settings, pid);
    let donors = boost::donors();
    let mut errors: Vec<String> = vec![];
    for &id in boost::ALL.iter() {
        if id == boost::Id::MemNow || want.contains(&id) {
            continue;
        }
        if boost::state(id, is_admin) == boost::State::On {
            if let Err(e) = boost::start(id, false, donors.clone()) {
                errors.push(format!("{}: {e}", id.title()));
            }
        }
    }
    for &id in &want {
        match boost::state(id, is_admin) {
            boost::State::On | boost::State::AlreadySet | boost::State::Busy => continue,
            boost::State::Unavailable(why) => errors.push(format!("{}: {why}", id.title())),
            _ => {
                if let Err(e) = boost::start(id, true, donors.clone()) {
                    errors.push(format!("{}: {e}", id.title()));
                }
            }
        }
    }
    if errors.is_empty() {
        settings.active = pid;
        profile::save(&settings).map_err(|e| e.to_string())?;
        return Ok(());
    }
    // откат к прежнему набору действий; профиль в настройках не меняем
    let old_ids = ids_of(&old, old.active);
    for &id in old_ids.iter() {
        if !want.contains(&id) && boost::state(id, is_admin) == boost::State::Off {
            let _ = boost::start(id, true, donors.clone());
        }
    }
    for &id in want.iter() {
        if !old_ids.contains(&id) && boost::state(id, is_admin) == boost::State::On {
            let _ = boost::start(id, false, donors.clone());
        }
    }
    Err(errors.join("; "))
}

pub fn revert_profile(is_admin: bool) -> Result<(), String> {
    let donors = boost::donors();
    let mut errors: Vec<String> = vec![];
    for &id in boost::ALL.iter() {
        if id == boost::Id::MemNow {
            continue;
        }
        if boost::state(id, is_admin) == boost::State::On {
            if let Err(e) = boost::start(id, false, donors.clone()) {
                errors.push(format!("{}: {e}", id.title()));
            }
        }
    }
    if !errors.is_empty() {
        return Err(errors.join("; "));
    }
    let mut settings = profile::load();
    settings.active = ProfileId::Default;
    profile::save(&settings).map_err(|e| e.to_string())
}

static TRIGGER_BUSY: AtomicBool = AtomicBool::new(false);
static NOTES: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Сообщения фоновых переключений профиля — забирает UI-поток.
pub fn take_notes() -> Vec<String> {
    std::mem::take(&mut *NOTES.lock().unwrap_or_else(|e| e.into_inner()))
}

fn note(msg: String) {
    NOTES.lock().unwrap_or_else(|e| e.into_inner()).push(msg);
}

/// Активирует или выключает автоматическое переключение профилей (по умолчанию выключено).
pub fn set_triggers(on: bool) -> Result<(), String> {
    let mut s = profile::load();
    s.triggers.enabled = on;
    profile::save(&s).map_err(|e| e.to_string())
}

/// Периодическая проверка триггеров (M7): работает, только если пользователь включил её в Центре;
/// учитывает лишь известные игры из списка и питание от батареи. Смена профиля — в фоне.
pub fn trigger_check(names: &[String], is_admin: bool) {
    let s = profile::load();
    if !s.triggers.enabled {
        return;
    }
    let gaming = trigger::game_running(names);
    let battery = trigger::on_battery();
    let Some(target) = trigger::decide(&s.triggers, gaming, battery, s.active) else { return };
    if TRIGGER_BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let res = apply_profile(target, is_admin);
        TRIGGER_BUSY.store(false, Ordering::SeqCst);
        match res {
            Ok(()) => note(tf!("Профиль «{}» включён автоматически", "Profile “{}” applied automatically", ar: "تم تفعيل الملف الشخصي «{}» تلقائيًا", ja: "プロファイル「{}」を自動的に適用しました", pt: "Perfil “{}” aplicado automaticamente", zh: "已自动应用配置文件“{}”", es: "Perfil «{}» aplicado automáticamente", de: "Profil „{}“ automatisch angewendet", fr: "Profil « {} » appliqué automatiquement", tr: "“{}” profili otomatik uygulandı", tw: "已自動套用「{}」設定檔", uk: "Профіль «{}» застосовано автоматично", pl: "Profil „{}” zastosowano automatycznie", target.title())),
            Err(e) => note(format!("{}: {e}", target.title())),
        }
    });
}
