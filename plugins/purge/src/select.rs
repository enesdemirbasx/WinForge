// What the GUI asks for: the listing of removable items (--items) and an exact chosen subset (--only) instead of the whole set.
use crate::{IN_USE, Item, TELEMETRY_TASKS, edge_setup, found, onedrive_setup, split, starts};

/// `--only "app:Microsoft.BingNews,task:\Microsoft\Windows\Foo,onedrive,edge"`: exactly the items the user ticked.
#[derive(Default, Debug, PartialEq)]
pub(super) struct Only {
    pub apps: Vec<String>,
    pub tasks: Vec<String>,
    pub od: bool,
    pub edge: bool,
}

pub(super) fn parse_only(s: &str) -> Only {
    let mut o = Only::default();
    for part in s.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        if let Some(a) = part.strip_prefix("app:") {
            o.apps.push(a.to_string());
        } else if let Some(t) = part.strip_prefix("task:") {
            o.tasks.push(t.to_string());
        } else if part.eq_ignore_ascii_case("onedrive") {
            o.od = true;
        } else if part.eq_ignore_ascii_case("edge") {
            o.edge = true;
        }
    }
    o
}

/// With `--only` the ticked items go, IN_USE included: the user saw the warning and chose them. `--all` is not needed there.
pub(super) fn chosen(items: Vec<Item>, all: bool, only: Option<&Only>) -> (Vec<Item>, Vec<Item>) {
    match only {
        Some(o) => items.into_iter().partition(|i| o.apps.iter().any(|a| a.eq_ignore_ascii_case(i.name()))),
        None => split(items, all),
    }
}

/// Scheduled tasks to touch: the ticked ones with `--only`, otherwise every telemetry task that still exists.
pub(super) fn tasks_picked(only: Option<&Only>, exists: &dyn Fn(&str) -> bool) -> Vec<&'static str> {
    TELEMETRY_TASKS.iter().copied().filter(|t| exists(t)).filter(|t| only.is_none_or(|o| o.tasks.iter().any(|x| x.eq_ignore_ascii_case(t)))).collect()
}

pub(super) fn want_od(od: bool, only: Option<&Only>) -> bool {
    only.map_or(od, |o| o.od)
}

pub(super) fn want_edge(edge: bool, only: Option<&Only>) -> bool {
    only.map_or(edge, |o| o.edge)
}

/// Machine-readable listing for the GUI: `app<TAB>installed|provisioned<TAB>name<TAB>junk|inuse`, `task<TAB>name`,
/// `onedrive<TAB>path or empty`, `edge<TAB>path or empty`. Nothing is changed.
pub(super) fn items_out() -> Result<(), String> {
    let items = found()?;
    for i in &items {
        let kind = match i {
            Item::Appx { .. } => "installed",
            Item::Prov { .. } => "provisioned",
        };
        let flag = if starts(i.name(), IN_USE) { "inuse" } else { "junk" };
        println!("app\t{kind}\t{}\t{flag}", i.name());
    }
    for t in tasks_picked(None, &crate::task_exists) {
        println!("task\t{t}");
    }
    println!("onedrive\t{}", onedrive_setup().map(|p| p.display().to_string()).unwrap_or_default());
    println!("edge\t{}", edge_setup().map(|p| p.display().to_string()).unwrap_or_default());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    #[test]
    fn only_picks_the_ticked_items_and_in_use_too() {
        let out = "appx|a|Microsoft.OutlookForWindows|False\nappx|b|MSTeams|False\nappx|c|Microsoft.BingNews|False\nprov|d|Microsoft.ZuneMusic\nprov|e|Microsoft.ZuneVideo\n";
        let names = |v: &[Item]| v.iter().map(|i| i.name().to_string()).collect::<Vec<_>>();
        let o = parse_only("app:microsoft.outlookforwindows, task:\\Microsoft\\Windows\\Test,onedrive,edge");
        assert_eq!(o.apps, ["microsoft.outlookforwindows"]);
        assert_eq!(o.tasks, [r"\Microsoft\Windows\Test"]);
        assert!(o.od && o.edge);
        let (go, stay) = chosen(parse(out), false, Some(&o));
        assert_eq!(names(&go), ["Microsoft.OutlookForWindows"]);
        assert_eq!(stay.len(), 4);
        let (go, _) = chosen(parse(out), true, Some(&Only::default()));
        assert!(go.is_empty(), "--only wins over --all");
    }

    #[test]
    fn only_tasks_are_filtered_to_known_ones() {
        let o = parse_only("task:\\Microsoft\\Windows\\Customer Experience Improvement Program\\Consolidator");
        let list = tasks_picked(Some(&o), &|t| t.contains("Consolidator"));
        assert_eq!(list.len(), 1);
        assert!(tasks_picked(Some(&o), &|_| false).is_empty());
        assert!(tasks_picked(None, &|_| true).len() >= list.len());
    }

    #[test]
    fn want_flags_follow_only_when_given() {
        let o = parse_only("edge");
        assert!(want_edge(false, Some(&o)));
        assert!(!want_od(true, Some(&o)));
        assert!(want_od(true, None));
    }
}
