//! What the user chose about installed components, apart from whether they are installed: a component can be
//! installed and enabled, installed and disabled, or not installed. Also the twelve card states the window shows.
//! Pure logic; a test target, `std` only.

use std::{collections::BTreeMap, fs, path::Path};

/// The card states of a component in the installer / manager window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Card {
    NotInstalled,
    Selected,
    Installing,
    Installed,
    Running,
    Stopped,
    Disabled,
    UpdateAvailable,
    Updating,
    Removing,
    Failed,
    RequiresRestart,
}

/// A job running for this component right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
    Installing,
    Updating,
    Removing,
}

/// What is known about one component when its card is drawn.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Facts {
    pub installed: bool,
    pub enabled: bool, // false = installed but turned off in the manager
    pub daemon: bool,  // runs a process of its own (bar, explorer, search, task manager)
    pub running: bool,
    pub selected: bool,
    pub stale: bool,          // files differ from what this installer carries
    pub job: Option<Job>,     // a job of this run
    pub failed: Option<String>, // last job on it failed
    pub restart: bool,        // a change waits for a restart
}

/// One state per component; the first that applies wins.
pub fn card(f: &Facts) -> Card {
    if let Some(j) = f.job {
        return match j {
            Job::Installing => Card::Installing,
            Job::Updating => Card::Updating,
            Job::Removing => Card::Removing,
        };
    }
    if f.failed.is_some() {
        return Card::Failed;
    }
    if f.restart && f.installed {
        return Card::RequiresRestart;
    }
    if f.installed {
        return if !f.enabled {
            Card::Disabled
        } else if f.stale {
            Card::UpdateAvailable
        } else if f.daemon && f.running {
            Card::Running
        } else if f.daemon {
            Card::Stopped
        } else {
            Card::Installed
        };
    }
    if f.selected { Card::Selected } else { Card::NotInstalled }
}

/// Parse `name<TAB>0|1` lines; unknown or damaged lines are skipped. Names are lower-cased.
fn parse(text: &str) -> BTreeMap<String, bool> {
    let mut m = BTreeMap::new();
    for line in text.lines() {
        let mut f = line.splitn(2, '\t');
        let (Some(name), Some(v)) = (f.next(), f.next()) else { continue };
        let name = name.trim().to_ascii_lowercase();
        match v.trim() {
            "0" => { m.insert(name, false); }
            "1" => { m.insert(name, true); }
            _ => {}
        }
    }
    m
}

fn encode(m: &BTreeMap<String, bool>) -> String {
    let mut s = String::new();
    for (k, v) in m {
        s.push_str(&format!("{k}\t{}\n", u8::from(*v)));
    }
    s
}

/// A component is enabled unless the user turned it off. A missing or unreadable file means: all enabled.
pub fn is_enabled(path: &Path, name: &str) -> bool {
    let Ok(text) = fs::read_to_string(path) else { return true };
    parse(&text).get(&name.to_ascii_lowercase()).copied().unwrap_or(true)
}

/// Remembers the choice; a link in place of the file is not followed.
pub fn set_enabled(path: &Path, name: &str, enabled: bool) -> std::io::Result<()> {
    if fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        let _ = fs::remove_file(path);
    }
    let mut m = fs::read_to_string(path).map(|t| parse(&t)).unwrap_or_default();
    m.insert(name.to_ascii_lowercase(), enabled);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, encode(&m))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts() -> Facts {
        Facts { enabled: true, ..Default::default() }
    }

    #[test]
    fn not_installed_is_selected_or_not() {
        assert_eq!(card(&facts()), Card::NotInstalled);
        assert_eq!(card(&Facts { selected: true, ..facts() }), Card::Selected);
    }

    #[test]
    fn installed_splits_into_installed_running_stopped() {
        let base = Facts { installed: true, ..facts() };
        assert_eq!(card(&base), Card::Installed); // a tool without a process
        let daemon = Facts { daemon: true, ..base.clone() };
        assert_eq!(card(&daemon), Card::Stopped);
        assert_eq!(card(&Facts { running: true, ..daemon }), Card::Running);
    }

    #[test]
    fn disabled_and_update_available_come_before_running() {
        let base = Facts { installed: true, daemon: true, running: true, ..facts() };
        assert_eq!(card(&Facts { enabled: false, ..base.clone() }), Card::Disabled);
        assert_eq!(card(&Facts { stale: true, ..base }), Card::UpdateAvailable);
    }

    #[test]
    fn job_failure_and_restart_take_precedence() {
        let base = Facts { installed: true, ..facts() };
        assert_eq!(card(&Facts { failed: Some("denied".into()), ..base.clone() }), Card::Failed);
        assert_eq!(card(&Facts { restart: true, ..base.clone() }), Card::RequiresRestart);
        assert_eq!(card(&Facts { job: Some(Job::Updating), ..base.clone() }), Card::Updating);
        assert_eq!(card(&Facts { job: Some(Job::Removing), ..base.clone() }), Card::Removing);
        assert_eq!(card(&Facts { job: Some(Job::Installing), ..base.clone() }), Card::Installing);
        // a restart flag on a component that is not installed means nothing
        assert_eq!(card(&Facts { restart: true, ..facts() }), Card::NotInstalled);
    }

    #[test]
    fn prefs_round_trip_and_default_to_enabled() {
        let p = std::env::temp_dir().join(format!("winforge-prefs-{}.txt", std::process::id()));
        let _ = fs::remove_file(&p);
        assert!(is_enabled(&p, "topbar"));
        set_enabled(&p, "TopBar", false).unwrap();
        assert!(!is_enabled(&p, "TOPBAR"));
        assert!(!is_enabled(&p, "topbar"));
        assert!(is_enabled(&p, "rust-search"));
        set_enabled(&p, "topbar", true).unwrap();
        assert!(is_enabled(&p, "topbar"));
        fs::write(&p, "a\t0\nbroken\nb\t2\nc\t1\n").unwrap();
        assert!(!is_enabled(&p, "a") && is_enabled(&p, "b") && is_enabled(&p, "c")); // a damaged line leaves the default: on
        let _ = fs::remove_file(&p);
    }
}
