// Item-level controls (M6, 9.10/9.12): every service, registry value, task, Defender exclusion and the hosts block
// can be listed with its state and switched on or off on its own, with its own undo entry.
use crate::apply::{apply_defender_values, apply_dns};
use crate::catalog::{BLOCK, DEF_PROCS, Cat, Group, HOSTS_BEGIN, UPD_TASKS, regs, services, upd_services};
use crate::journal::{Log, apply_file, apply_regs, apply_services, apply_tasks};
use crate::probe::{
    DEF_KEYS, Val, defender_exclusions, defender_item_values, defender_items, hosts_path, journal_path, read_hosts,
    reg_val, start_mode, starts_with_any, task_enabled, tasks,
};
use crate::undo::{UndoEntry, undo_item};
use winforge_common::{
    t, tf,
    tweaks::{TELEMETRY_TASKS, bg_regs, ntfs_regs, vbs_regs},
};

#[derive(Clone, PartialEq, Debug)]
pub(crate) enum Target {
    Svc(String),
    Reg(String),
    Task(String),
    Def(String),
    Hosts,
}

fn reg_all() -> Vec<(&'static str, &'static str, u32, &'static str)> {
    regs().into_iter().chain(ntfs_regs()).chain(bg_regs()).chain(vbs_regs()).collect()
}

/// `svc:<name>`, `reg:<value>`, `task:<path>`, `def:<key>`, `hosts:block`; anything outside the catalogs is refused.
pub(crate) fn parse(key: &str) -> Option<Target> {
    let (kind, rest) = key.split_once(':')?;
    let rest = rest.trim();
    if rest.is_empty() {
        return None;
    }
    Some(match kind.trim().to_ascii_lowercase().as_str() {
        "svc" => Target::Svc(services().into_iter().chain(upd_services()).map(|s| s.0).find(|n| n.eq_ignore_ascii_case(rest))?.to_string()),
        "reg" => Target::Reg(reg_all().into_iter().map(|r| r.1).find(|v| v.eq_ignore_ascii_case(rest))?.to_string()),
        "task" if starts_with_any(rest, TELEMETRY_TASKS) || starts_with_any(rest, UPD_TASKS) => Target::Task(rest.to_string()),
        "def" => Target::Def(DEF_KEYS.iter().find(|k| k.eq_ignore_ascii_case(rest))?.to_string()),
        "hosts" if rest.eq_ignore_ascii_case("block") => Target::Hosts,
        _ => return None,
    })
}

impl Target {
    pub(crate) fn key(&self) -> String {
        match self {
            Target::Svc(n) => format!("svc:{n}"),
            Target::Reg(v) => format!("reg:{v}"),
            Target::Task(p) => format!("task:{p}"),
            Target::Def(k) => format!("def:{k}"),
            Target::Hosts => "hosts:block".to_string(),
        }
    }

    /// The undo file this item's change is recorded in.
    pub(crate) fn file(&self) -> &'static str {
        match self {
            Target::Svc(n) => Cat::of_svc(n).map_or(Group::Updaters.file(), Cat::file),
            Target::Reg(v) => Cat::of_reg(v).map_or_else(|| reg_group(v), Cat::file),
            Target::Task(p) => Cat::of_task(p).map_or(Group::Updaters.file(), Cat::file),
            Target::Def(_) => Group::Defender.file(),
            Target::Hosts => Group::Dns.file(),
        }
    }
}

fn reg_group(v: &str) -> &'static str {
    if ntfs_regs().iter().any(|r| r.1.eq_ignore_ascii_case(v)) {
        Group::Ntfs.file()
    } else if bg_regs().iter().any(|r| r.1.eq_ignore_ascii_case(v)) {
        Group::Background.file()
    } else if vbs_regs().iter().any(|r| r.1.eq_ignore_ascii_case(v)) {
        Group::Vbs.file()
    } else {
        Group::Base.file()
    }
}

fn svc_state(name: &str) -> &'static str {
    match start_mode(name) {
        None => "na",
        Some("disabled") => "on",
        Some(_) => "off",
    }
}

fn reg_state(key: &str, value: &str, data: u32) -> &'static str {
    match reg_val(key, value) {
        Val::Dword(d) if d == data => "on",
        Val::Dword(_) | Val::Missing => "off",
        Val::Other => "na",
    }
}

fn task_state(path: &str) -> &'static str {
    match task_enabled(path) {
        Some(false) => "on",
        Some(true) => "off",
        None => "na",
    }
}

fn def_state(have: Option<&[String]>, vals: &[String]) -> &'static str {
    let Some(have) = have else { return "na" };
    if vals.is_empty() {
        return "na";
    }
    let n = vals.iter().filter(|v| have.iter().any(|h| h.eq_ignore_ascii_case(v))).count();
    if n == 0 {
        "off"
    } else if n == vals.len() {
        "on"
    } else {
        "partial"
    }
}

fn hosts_state() -> &'static str {
    if read_hosts(&hosts_path()).is_ok_and(|text| text.contains(HOSTS_BEGIN)) { "on" } else { "off" }
}

pub(crate) fn state(target: &Target) -> &'static str {
    match target {
        Target::Svc(n) => svc_state(n),
        Target::Reg(v) => reg_all().into_iter().find(|r| r.1.eq_ignore_ascii_case(v)).map_or("na", |(k, v, d, _)| reg_state(k, v, d)),
        Target::Task(p) => task_state(p),
        Target::Def(k) => {
            let have = defender_exclusions().ok();
            def_state(have.as_deref(), &defender_item_values(k))
        }
        Target::Hosts => hosts_state(),
    }
}

fn task_desc() -> &'static str {
    t!("задача планировщика", "scheduled task", ar: "مهمة مجدولة", ja: "スケジュールされたタスク", pt: "tarefa agendada", zh: "计划任务", es: "tarea programada", de: "geplante Aufgabe", fr: "tâche planifiée", tr: "zamanlanmış görev", tw: "排程工作", uk: "заплановане завдання", pl: "zadanie harmonogramu")
}

fn hosts_desc() -> String {
    tf!("{0} рекламных и следящих доменов", "{0} ad/tracker domains", ar: "{0} نطاق إعلانات/تتبع", ja: "{0} 個の広告・トラッカー ドメイン", pt: "{0} domínios de anúncios e rastreadores", zh: "{0} 个广告和跟踪域名", es: "{0} dominios de anuncios/rastreo", de: "{0} Werbe-/Tracker-Domains", fr: "{0} domaines publicitaires/de suivi", tr: "{0} reklam/izleyici alan adı", tw: "{0} 個廣告與追蹤網域", uk: "{0} рекламних і стежних доменів", pl: "{0} domen reklamowych/śledzących", BLOCK.len())
}

/// One line per item: `key<TAB>state<TAB>description`.
pub(crate) fn list() -> String {
    let mut out = String::new();
    for (name, why) in services().into_iter().chain(upd_services()) {
        out += &format!("svc:{name}\t{}\t{why}\n", svc_state(name));
    }
    for (key, value, data, why) in reg_all() {
        out += &format!("reg:{value}\t{}\t{why}\n", reg_state(key, value, data));
    }
    let mut names = tasks(TELEMETRY_TASKS);
    names.extend(tasks(UPD_TASKS));
    names.sort();
    names.dedup();
    for p in names {
        out += &format!("task:{p}\t{}\t{}\n", task_state(&p), task_desc());
    }
    let have = defender_exclusions().ok();
    for item in defender_items() {
        let st = def_state(have.as_deref(), &item.values);
        out += &format!("def:{}\t{st}\t{}\n", item.key, item.values.join(", "));
    }
    out += &format!("hosts:block\t{}\t{}\n", hosts_state(), hosts_desc());
    out
}

/// Current and wanted DWORD for every registry value: `reg:<value><TAB>now<TAB>wanted`.
pub(crate) fn values() -> String {
    let mut out = String::new();
    for (key, value, data, _) in reg_all() {
        let now = match reg_val(key, value) {
            Val::Dword(d) => d.to_string(),
            Val::Missing => "-".to_string(),
            Val::Other => "?".to_string(),
        };
        out += &format!("reg:{value}\t{now}\t{data}\n");
    }
    out
}

fn apply_def(k: &str, log: &mut Log) -> Result<u32, String> {
    let have = defender_exclusions()?;
    let vals: Vec<String> = defender_item_values(k).into_iter().filter(|v| !have.iter().any(|h| h.eq_ignore_ascii_case(v))).collect();
    if DEF_PROCS.iter().any(|p| p.eq_ignore_ascii_case(k)) {
        apply_defender_values(&[], &vals, log)
    } else {
        apply_defender_values(&vals, &[], log)
    }
}

pub(crate) fn apply(target: &Target) -> Result<(), String> {
    apply_file(journal_path(target.file()), |log| match target {
        Target::Svc(n) => apply_services(&[(n.as_str(), "")], log),
        Target::Reg(v) => match reg_all().into_iter().find(|r| r.1.eq_ignore_ascii_case(v)) {
            Some((k, val, data, why)) => apply_regs(&[(k, val, data, why)], log),
            None => Ok(1),
        },
        Target::Task(p) => apply_tasks(&[p.as_str()], log),
        Target::Def(k) => apply_def(k, log),
        Target::Hosts => apply_dns(log),
    })
}

fn same_reg(key: &str, value: &str, wanted: &str) -> bool {
    let Some((k, v, _, _)) = reg_all().into_iter().find(|r| r.1.eq_ignore_ascii_case(wanted)) else { return false };
    if !k.eq_ignore_ascii_case(key) {
        return false;
    }
    // debloat up to 0.8.8 wrote SubscribedContent-<id>Value: its undo entries still belong to the item
    let legacy = value.starts_with("SubscribedContent-") && value.ends_with("Value");
    let value = if legacy { value.replace("Value", "Enabled") } else { value.to_string() };
    value.eq_ignore_ascii_case(v)
}

fn matches(entry: &UndoEntry<'_>, target: &Target) -> bool {
    match (entry, target) {
        (UndoEntry::Service { name, .. }, Target::Svc(n)) => name.eq_ignore_ascii_case(n),
        (UndoEntry::Registry { key, value, .. }, Target::Reg(v)) => same_reg(key, value, v),
        (UndoEntry::EnableTask(name), Target::Task(p)) => starts_with_any(name, &[p.as_str()]),
        (UndoEntry::DefenderExclusion { value, .. }, Target::Def(k)) => {
            k.eq_ignore_ascii_case(value) || defender_item_values(k).iter().any(|v| v.eq_ignore_ascii_case(value))
        }
        (UndoEntry::HostsBlock, Target::Hosts) => true,
        _ => false,
    }
}

/// Undoes only this item, from its own undo file or the legacy group-wide Base file.
pub(crate) fn undo(target: &Target) -> Result<(), String> {
    let main = journal_path(target.file());
    let base = journal_path(Group::Base.file());
    let mut candidates = vec![main.clone()];
    if main != base && base.is_file() {
        candidates.push(base);
    }
    let existing: Vec<_> = candidates.into_iter().filter(|p| p.is_file()).collect();
    if existing.is_empty() {
        return undo_item(&main, |e| matches(e, target));
    }
    for path in existing {
        undo_item(&path, |e| matches(e, target))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_accepts_catalog_items_and_refuses_others() {
        assert_eq!(parse("svc:diagtrack"), Some(Target::Svc("DiagTrack".into())));
        assert_eq!(parse("svc:AdobeARMservice"), Some(Target::Svc("AdobeARMservice".into())));
        assert_eq!(parse("reg:allowtelemetry"), Some(Target::Reg("AllowTelemetry".into())));
        assert_eq!(parse("reg:NtfsDisableLastAccessUpdate"), Some(Target::Reg("NtfsDisableLastAccessUpdate".into())));
        assert_eq!(parse("def:CARGO.EXE"), Some(Target::Def("cargo.exe".into())));
        assert_eq!(parse("hosts:BLOCK"), Some(Target::Hosts));
        assert_eq!(parse("task:\\Microsoft\\Windows\\Application Experience\\ProgramDataUpdater"), Some(Target::Task(r"\Microsoft\Windows\Application Experience\ProgramDataUpdater".into())));
        for bad in ["", "svc:", "svc:WinDefend", "hosts:x", "def:foo", "reg:EnableLUA", "task:\\Microsoft\\x", "nope:1"] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn keys_round_trip() {
        for k in ["svc:DiagTrack", "reg:AllowTelemetry", "def:cargo.exe", "hosts:block", r"task:\Adobe Acrobat Update Task"] {
            assert_eq!(parse(k).unwrap().key(), k);
        }
    }

    #[test]
    fn file_selection_follows_the_catalog() {
        let f = |k: &str| parse(k).unwrap().file();
        assert_eq!(f("svc:DiagTrack"), Cat::Telemetry.file());
        assert_eq!(f("svc:AdobeARMservice"), Group::Updaters.file());
        assert_eq!(f("reg:TurnOffWindowsCopilot"), Cat::Copilot.file());
        assert_eq!(f("reg:NtfsDisableLastAccessUpdate"), Group::Ntfs.file());
        assert_eq!(f("reg:NtfsDisable8dot3NameCreation"), Group::Ntfs.file());
        assert_eq!(f("def:cargo"), Group::Defender.file());
        assert_eq!(f("hosts:block"), Group::Dns.file());
    }

    #[test]
    fn legacy_subscribed_content_name_matches_its_item() {
        let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
        assert!(same_reg(key, "SubscribedContent-338388Value", "SubscribedContent-338388Enabled"));
        assert!(same_reg(key, "SubscribedContent-338388Enabled", "SubscribedContent-338388Enabled"));
        assert!(!same_reg(key, "SubscribedContent-1Value", "SubscribedContent-338388Enabled"));
        assert!(!same_reg(r"HKLM\Other", "SubscribedContent-338388Enabled", "SubscribedContent-338388Enabled"));
    }
}
