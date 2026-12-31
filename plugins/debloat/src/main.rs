// debloat                      show what would change (nothing is modified)
// debloat --apply              apply (admin); the old value of every change is written to the undo file BEFORE the change
// debloat --undo               put every value and service back exactly as it was
// debloat <cmd> <group>...     the same for optional groups, each with its own undo file (rtaskmgr's Speed page uses them):
//   updaters   third-party updater services and tasks off, one weekly `winget upgrade --all` task instead (browsers keep theirs)
//   defender   Defender exclusions for build caches and game libraries (opt-in: those folders are no longer scanned)
//   ntfs       NTFS stops updating last-access times and creating 8.3 short names (after a reboot)
//   dns        ad and tracker domains blocked in the hosts file
//   background Store apps kept out of the background, no peer-to-peer update sharing, startup apps without Explorer's delay,
//              Defender's scheduled scans at low CPU priority
//   vbs        virtualization-based security and memory integrity off (opt-in: faster games, weaker protection; after a reboot)
// debloat --status <group>...  prints on/off; exit code 0 = all applied (their undo files exist)
//
// One item or one category at a time (the Performance Center GUI calls these):
// debloat --items              every item as `key<TAB>state<TAB>description` (svc:, reg:, task:, def:, hosts:block)
// debloat --item <key> [--apply|--undo]   one item's state, or switch it on / undo only that item
// debloat --cat <key> [--apply|--undo]    one category's state, or switch it on / undo only that category
// debloat --values             current and wanted DWORD of every registry item
// debloat --allowlist          domains left out of the hosts block
// debloat --allow <domain> | --unallow <domain>   keep a blocked domain reachable / block it again
// debloat --flush              flush the DNS resolver cache
//
// Only reversible things. Not touched on purpose: Windows Update, Print Spooler, Xbox/Game services, SysMain, installed apps,
// browser updaters (a browser must patch itself quickly), Microsoft domains in hosts (Defender flags that as hijacking).
// Side effect worth knowing: Edge shows "managed by your organization" while its two policies below are set.
mod apply;
mod catalog;
mod dns;
mod items;
mod journal;
mod ours;
mod probe;
mod undo;

use apply::{apply, apply_cat, plan};
use catalog::{Cat, Group};
use dns::set_allowed;
use probe::{dns_allow_path, flush_dns, journal_path, read_allowlist, undo_path};
use undo::{undo, undo_file};
use winforge_common::{t, tf};

fn state_word(on: bool) -> &'static str {
    if on {
        t!("включено", "on", ar: "تشغيل", ja: "オン", pt: "ligado", zh: "开", es: "activado", de: "an", fr: "activé", tr: "açık", tw: "開啟", uk: "увімкнено", pl: "włączone")
    } else {
        t!("выключено", "off", ar: "إيقاف", ja: "オフ", pt: "desligado", zh: "关", es: "desactivado", de: "aus", fr: "désactivé", tr: "kapalı", tw: "關閉", uk: "вимкнено", pl: "wyłączone")
    }
}

fn report(r: Result<(), String>, failed: &mut bool) {
    if let Err(e) = r {
        eprintln!("{e}");
        *failed = true;
    }
}

fn usage(msg: String) -> ! {
    eprintln!("{msg}");
    std::process::exit(2); // before anything is changed
}

fn main() {
    winforge_common::launch::trust_env();
    winforge_common::utf8_console();
    let args: Vec<String> = winforge_common::launch::args().skip(1).collect();
    let (mut names, mut flags, mut item, mut cat) = (vec![], vec![], None, None);
    let (mut allow, mut unallow) = (vec![], vec![]);
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "--item" | "--cat" | "--allow" | "--unallow" => {
                let Some(v) = args.get(i + 1) else {
                    usage(tf!("для {a} нужно значение", "{a} needs a value", ar: "{a} يحتاج إلى قيمة", ja: "{a} には値が必要です", pt: "{a} precisa de um valor", zh: "{a} 需要一个值", es: "{a} necesita un valor", de: "{a} braucht einen Wert", fr: "{a} attend une valeur", tr: "{a} bir değer gerektirir", tw: "{a} 需要一個值", uk: "{a} потребує значення", pl: "{a} wymaga wartości"));
                };
                match a {
                    "--item" => item = Some(v.clone()),
                    "--cat" => cat = Some(v.clone()),
                    "--allow" => allow.push(v.clone()),
                    _ => unallow.push(v.clone()),
                }
                i += 2;
            }
            "--apply" | "--undo" | "--status" | "--items" | "--values" | "--flush" | "--allowlist" => {
                flags.push(a.to_string());
                i += 1;
            }
            _ if a.starts_with("--") => usage(tf!("неизвестный параметр '{a}'", "unknown option '{a}'", ar: "خيار غير معروف '{a}'", ja: "不明なオプション '{a}'", pt: "opção desconhecida '{a}'", zh: "未知的选项 '{a}'", es: "opción desconocida '{a}'", de: "unbekannte Option '{a}'", fr: "option inconnue '{a}'", tr: "bilinmeyen seçenek '{a}'", tw: "未知的選項 '{a}'", uk: "невідомий параметр '{a}'", pl: "nieznana opcja '{a}'")),
            _ => {
                names.push(a.to_string());
                i += 1;
            }
        }
    }
    let has = |f: &str| flags.iter().any(|x| x == f);
    let mut failed = false;

    let standalone = has("--items") || has("--values") || has("--flush") || has("--allowlist") || !allow.is_empty() || !unallow.is_empty();
    if standalone {
        if has("--items") {
            print!("{}", items::list());
        }
        if has("--values") {
            print!("{}", items::values());
        }
        if has("--flush") {
            flush_dns();
        }
        if has("--allowlist") {
            for d in read_allowlist(&dns_allow_path()) {
                println!("{d}");
            }
        }
        for d in &allow {
            report(set_allowed(d, true), &mut failed);
        }
        for d in &unallow {
            report(set_allowed(d, false), &mut failed);
        }
    } else if item.is_some() && cat.is_some() {
        usage(t!("элемент и категория не могут использоваться вместе", "item and category cannot be used together", ar: "لا يمكن استخدام العنصر والفئة معًا", ja: "項目とカテゴリは同時に指定できません", pt: "item e categoria não podem ser usados juntos", zh: "项目和类别不能同时使用", es: "elemento y categoría no pueden usarse juntos", de: "Element und Kategorie können nicht zusammen verwendet werden", fr: "un élément et une catégorie ne peuvent pas être utilisés ensemble", tr: "öğe ve kategori birlikte kullanılamaz", tw: "項目與類別不能同時使用", uk: "елемент і категорія не можуть використовуватися разом", pl: "elementu i kategorii nie można użyć razem").into());
    } else if let Some(key) = &item {
        let Some(t) = items::parse(key) else {
            usage(tf!("неизвестный элемент '{key}'", "unknown item '{key}'", ar: "عنصر غير معروف '{key}'", ja: "不明な項目 '{key}'", pt: "item desconhecido '{key}'", zh: "未知的项目 '{key}'", es: "elemento desconocido '{key}'", de: "unbekanntes Element '{key}'", fr: "élément inconnu '{key}'", tr: "bilinmeyen öğe '{key}'", tw: "未知的項目 '{key}'", uk: "невідомий елемент '{key}'", pl: "nieznany element '{key}'"));
        };
        if has("--apply") {
            report(items::apply(&t), &mut failed);
        } else if has("--undo") {
            report(items::undo(&t), &mut failed);
        } else {
            println!("{}\t{}", t.key(), items::state(&t));
        }
    } else if let Some(key) = &cat {
        let Some(c) = Cat::parse(key) else {
            usage(tf!("неизвестная категория '{key}'", "unknown category '{key}'", ar: "فئة غير معروفة '{key}'", ja: "不明なカテゴリ '{key}'", pt: "categoria desconhecida '{key}'", zh: "未知的类别 '{key}'", es: "categoría desconocida '{key}'", de: "unbekannte Kategorie '{key}'", fr: "catégorie inconnue '{key}'", tr: "bilinmeyen kategori '{key}'", tw: "未知的類別 '{key}'", uk: "невідома категорія '{key}'", pl: "nieznana kategoria '{key}'"));
        };
        if has("--apply") {
            report(apply_cat(c), &mut failed);
        } else if has("--undo") {
            report(undo_file(&journal_path(c.file())), &mut failed);
        } else {
            let on = journal_path(c.file()).is_file();
            println!("{}\t{}", c.key(), state_word(on));
            failed |= !on;
        }
    } else {
        let mut groups = vec![];
        for g in &names {
            let Some(group) = Group::parse(g) else {
                usage(tf!("неизвестная группа '{g}' (updaters, defender, ntfs, dns, background, vbs)", "unknown group '{g}' (updaters, defender, ntfs, dns, background, vbs)", ar: "مجموعة غير معروفة '{g}' (updaters, defender, ntfs, dns, background, vbs)", ja: "不明なグループ '{g}' (updaters、defender、ntfs、dns、background、vbs)", pt: "grupo desconhecido '{g}' (updaters, defender, ntfs, dns, background, vbs)", zh: "未知的组 '{g}'（updaters、defender、ntfs、dns、background、vbs）", es: "grupo desconocido '{g}' (updaters, defender, ntfs, dns, background, vbs)", de: "unbekannte Gruppe '{g}' (updaters, defender, ntfs, dns, background, vbs)", fr: "groupe inconnu '{g}' (updaters, defender, ntfs, dns, background, vbs)", tr: "'{g}' grubu bilinmiyor (updaters, defender, ntfs, dns, background, vbs)", tw: "未知的群組 '{g}'（updaters、defender、ntfs、dns、background、vbs）", uk: "невідома група '{g}' (updaters, defender, ntfs, dns, background, vbs)", pl: "nieznana grupa '{g}' (updaters, defender, ntfs, dns, background, vbs)"));
            };
            groups.push(group);
        }
        if groups.is_empty() {
            groups.push(Group::Base);
        }
        for (i, &group) in groups.iter().enumerate() {
            let r = if has("--status") {
                let on = undo_path(group).is_file();
                println!("{}{}", if groups.len() > 1 { format!("{}: ", names[i]) } else { String::new() }, state_word(on));
                failed |= !on;
                Ok(())
            } else if has("--apply") {
                apply(group)
            } else if has("--undo") {
                undo(group)
            } else {
                plan(group);
                Ok(())
            };
            report(r, &mut failed);
        }
    }
    std::process::exit(failed as i32);
}

#[cfg(test)]
mod tests {
    use crate::{apply::*, catalog::*, probe::*, undo::*};
    use std::{env, fs, io, path::Path};
    use winforge_common::tweaks::{bg_regs, ntfs_regs, vbs_regs};

    #[test]
    fn undo_treats_only_a_missing_journal_as_success() {
        let path = Path::new("undo.txt");
        let absent = Err(io::ErrorKind::NotFound.into());
        assert!(undo_journal(path, absent, |_| panic!("unexpected restore")).is_ok());
        for kind in [io::ErrorKind::PermissionDenied, io::ErrorKind::InvalidData] {
            let error = Err(kind.into());
            assert!(undo_journal(path, error, |_| panic!("unexpected restore")).is_err());
        }
    }

    #[test]
    fn undo_leaves_journal_intact_until_a_retry_succeeds() {
        let dir = env::temp_dir().join(format!(
            "winforge-debloat-undo-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos(),
        ));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("undo.txt");
        for invalid in [
            "svc|DiagTrack|auto\nunknown|record\nhosts|block\n",
            "svc|DiagTrack|auto\nreg|HKLM\\Example|Value|invalid\n",
            "svc|DiagTrack|auto\nreg|HKLM\\Example|Value|1",
        ] {
            fs::write(&path, invalid).unwrap();
            assert!(undo_journal(&path, fs::read_to_string(&path), |_| panic!("unexpected restore")).is_err());
            assert_eq!(fs::read_to_string(&path).unwrap(), invalid);
        }

        let journal = "svc|DiagTrack|auto\r\nsvc|DiagTrack|demand\r\n";
        fs::write(&path, journal).unwrap();
        assert!(undo_journal(&path, fs::read_to_string(&path), |_| false).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), journal);

        let mut modes = Vec::new();
        undo_journal(&path, fs::read_to_string(&path), |entry| {
            let UndoEntry::Service { mode, .. } = entry else { panic!("unexpected entry") };
            modes.push(mode.to_owned());
            true
        }).unwrap();
        assert_eq!(modes, ["demand", "auto"]);
        assert!(!path.exists());
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn defender_undo_can_retry_after_only_one_exclusion_was_removed() {
        let mut present = [true, true];
        let mut restore = |index: usize, interrupted: bool| {
            let (kind, value) = [("Path", r"C:\Build"), ("Process", "build.exe")][index];
            restore_defender_exclusion(kind, value, |script| {
                if script.starts_with("Remove-MpPreference") {
                    let removed = present[index] && !interrupted;
                    if removed {
                        present[index] = false;
                    }
                    (removed, String::new())
                } else {
                    assert!(script.starts_with("$p=Get-MpPreference -ErrorAction Stop;"));
                    assert!(script.contains("HideExclusionsFromLocalAdmins") && script.contains("$visibility.Value -eq 0"));
                    assert!(script.contains(&format!(".Exclusion{kind} -notcontains {}", psq(value))));
                    (true, if present[index] { "" } else { "absent\r\n" }.into())
                }
            })
        };

        assert!(restore(0, false));
        assert!(!restore(1, true));
        assert!(restore(0, false));
        assert!(restore(1, false));
        assert_eq!(present, [false, false]);
    }

    #[test]
    fn powershell_stops_at_a_missing_cmdlet() {
        assert!(!ps("$p=Get-NoSuchCmdletWinrust -ErrorAction Stop; $p.ExclusionPath").0);
        assert!(ps("$p=1; $p").0);
    }

    #[test]
    fn defender_undo_does_not_accept_absence_from_a_failed_query() {
        assert!(!restore_defender_exclusion("Path", r"C:\Build", |script| {
            let output = if script.starts_with("Remove-MpPreference") { "" } else { "absent\r\n" };
            (false, output.into())
        }));
    }

    #[test]
    fn undo_task_only_accepts_explicitly_confirmed_absence() {
        let task = r"\Vendor\Update";
        assert!(task_is_missing(task, |script| {
            assert!(script.contains(r"GetFolder('\Vendor').GetTask('Update')"));
            (true, "absent\r\n".into())
        }));
        assert!(!task_is_missing(task, |_| (true, String::new())));
        assert!(!task_is_missing(task, |_| (false, "absent".into())));
    }

    #[test]
    fn reads_values_and_start_modes_natively() {
        let nt = r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion";
        assert!(matches!(reg_val(nt, "CurrentMajorVersionNumber"), Val::Dword(d) if d >= 10));
        assert_eq!(reg_val(nt, "ProductName"), Val::Other, "REG_SZ is not ours to overwrite");
        assert_eq!(reg_val(nt, "no-such-value-winforge"), Val::Missing);
        // the native start mode agrees with what sc.exe (the old way) reports, for every service debloat touches.
        // sc.exe translates the field name (START_TYPE is TIPO_INICIO on a Spanish Windows) but not the value
        // ("2   AUTO_START"), so the line is found by its value: a number, then the mode.
        for (svc, _) in services().into_iter().chain(upd_services()) {
            let (ok, out) = run("sc.exe", &["qc", svc]);
            let line = out
                .lines()
                .find(|l| {
                    ok && l.split_once(':').is_some_and(|(_, v)| {
                        v.trim_start().starts_with(|c: char| c.is_ascii_digit()) && (v.contains("_START") || v.contains("DISABLED"))
                    })
                })
                .unwrap_or("");
            let sc = if line.contains("DISABLED") { Some("disabled") } else if line.contains("DEMAND_START") { Some("demand") } else if line.contains("AUTO_START") { Some(if line.contains("DELAYED") { "delayed-auto" } else { "auto" }) } else { None };
            assert_eq!(start_mode(svc), sc, "{svc}");
        }
    }

    #[test]
    fn every_registry_item_is_hkcu_or_hklm_and_unique() {
        let mut seen = std::collections::HashSet::new();
        for (k, v, _, _) in regs().into_iter().chain(ntfs_regs()).chain(bg_regs()).chain(vbs_regs()) {
            assert!(k.starts_with("HKLM\\") || k.starts_with("HKCU\\"), "{k}");
            assert!(seen.insert((k, v)), "duplicate {k} {v}");
        }
    }

    #[test]
    fn task_names_from_schtasks_csv() {
        let csv = "\r\n\"\\Adobe Acrobat Update Task\",\"21.11.2026 10:00:00\",\"Готово\"\r\n\"\\Mozilla\\Firefox Background Update 308046B0AF4A39CB\",\"N/A\",\"Ready\"\r\n\"\\Mozilla\\Firefox Background Update 308046B0AF4A39CB\",\"N/A\",\"Ready\"\r\nINFO: x\r\n";
        assert_eq!(parse_task_names(csv), vec![r"\Adobe Acrobat Update Task", r"\Mozilla\Firefox Background Update 308046B0AF4A39CB"]);
    }

    #[test]
    fn steam_library_paths() {
        let vdf = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"C:\\\\Program Files (x86)\\\\Steam\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\SteamLibrary\"\n\t}\n}";
        assert_eq!(parse_vdf_paths(vdf), vec![r"C:\Program Files (x86)\Steam", r"D:\SteamLibrary"]);
    }

    #[test]
    fn undo_refuses_what_debloat_never_changes() {
        for ours in ["svc|DiagTrack|auto", r"reg|HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager|SubscribedContent-338388Value|-", r"task|\Microsoft\Windows\Application Experience\Microsoft Compatibility Appraiser Exp", r"reg|HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection|AllowTelemetry|-", r"task|\Adobe Acrobat Update Task", r"newtask|\WinForge\Update apps"] {
            assert!(known(&parse_undo_line(ours).unwrap()), "{ours}");
        }
        for planted in ["svc|WinDefend|disabled", r"reg|HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System|EnableLUA|0", r"reg|HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager|SubscribedContent-1Value|-", r"task|\Microsoft\x", r"newtask|\Microsoft\x"] {
            assert!(!known(&parse_undo_line(planted).unwrap()), "{planted}");
        }
    }

    #[test]
    fn undo_accepts_a_service_that_is_gone() {
        let gone = upd_services().into_iter().map(|s| s.0).find(|s| !winforge_common::svc::exists(s));
        if let Some(name) = gone {
            assert!(restore_entry(UndoEntry::Service { name, mode: "demand" }), "{name}");
        }
    }

    #[test]
    fn suggestions_use_the_name_windows_reads() {
        for (_, value, _, _) in regs().iter().filter(|r| r.0.ends_with("ContentDeliveryManager")) {
            assert!(value.ends_with("Enabled"), "{value}");
        }
    }

    #[test]
    fn hosts_keeps_bytes_that_are_not_utf8() {
        let path = env::temp_dir().join(format!("winforge-hosts-{}", std::process::id()));
        fs::write(&path, b"# \xcf\xf0\r\n").unwrap();
        write_hosts(&path, &read_hosts(&path).unwrap()).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"# \xcf\xf0\r\n");
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn hosts_block_round_trips() {
        let orig = "# Copyright\r\n127.0.0.1 localhost\r\n";
        let with = format!("{}\r\n\r\n{}", orig.trim_end(), hosts_block());
        assert_eq!(strip_block(&with), "# Copyright\r\n127.0.0.1 localhost\r\n");
        let with_tail = format!("{with}10.0.0.1 nas\r\n");
        assert_eq!(strip_block(&with_tail), "# Copyright\r\n127.0.0.1 localhost\r\n10.0.0.1 nas\r\n");
        assert_eq!(strip_block(&hosts_block()), "");
        assert_eq!(strip_block(orig), orig);
    }

    #[test]
    fn block_list_is_clean() {
        let mut seen = std::collections::HashSet::new();
        for d in BLOCK {
            assert!(seen.insert(*d), "duplicate {d}");
            assert!(!d.contains(' ') && d.contains('.'), "{d}");
            for ms in ["microsoft", "windows", "msn.com", "live.com", "bing.com", "office", "skype", "xbox"] {
                assert!(!d.contains(ms), "Microsoft domain {d}: Defender flags it");
            }
        }
    }

    #[test]
    fn groups_parse_and_have_own_files() {
        let gs = ["updaters", "defender", "ntfs", "dns", "background", "vbs"].map(|g| Group::parse(g).unwrap());
        let files: std::collections::HashSet<_> = gs.iter().map(|g| g.file()).chain([Group::Base.file()]).collect();
        assert_eq!(files.len(), 7);
        assert_eq!((Group::parse("x"), Group::parse("DEFENDER")), (None, Some(Group::Defender)));
    }

    #[test]
    fn updaters_require_winget_before_disabling_anything() {
        assert!(can_replace_updaters(false).is_err());
        assert!(can_replace_updaters(true).is_ok());
    }
}
