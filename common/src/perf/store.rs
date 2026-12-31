//! Baseline and after-files of the performance center under `%ProgramData%\WinForge\perf\`: one JSON snapshot per
//! file, named `before-<unix seconds>.json` or `after-<unix seconds>.json`.
use super::metric::Snapshot;
use std::path::{Path, PathBuf};

pub fn dir() -> PathBuf {
    PathBuf::from(crate::launch::program_data_dir()).join(r"WinForge\perf")
}

pub fn before_name(ts: u64) -> String {
    format!("before-{ts}.json")
}

pub fn after_name(ts: u64) -> String {
    format!("after-{ts}.json")
}

/// Parses `before-1740000000.json` / `after-...json` into (is_after, ts).
pub fn parse_name(name: &str) -> Option<(bool, u64)> {
    let stem = name.strip_suffix(".json")?;
    let (is_after, rest) = match stem.strip_prefix("before-") {
        Some(r) => (false, r),
        None => (true, stem.strip_prefix("after-")?),
    };
    Some((is_after, rest.parse().ok()?))
}

/// Writes the snapshot into `dir` (created if missing) and returns the file path.
pub fn save_in(dir: &Path, after: bool, snap: &Snapshot) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let name = if after { after_name(snap.ts) } else { before_name(snap.ts) };
    let path = dir.join(name);
    std::fs::write(&path, snap.encode())?;
    Ok(path)
}

pub fn save_before(snap: &Snapshot) -> std::io::Result<PathBuf> {
    save_in(&dir(), false, snap)
}

pub fn save_after(snap: &Snapshot) -> std::io::Result<PathBuf> {
    save_in(&dir(), true, snap)
}

/// All readable snapshots in `dir`, oldest first.
pub fn list_in(dir: &Path) -> Vec<Snapshot> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut snaps: Vec<Snapshot> = rd
        .filter_map(|e| e.ok())
        .filter_map(|e| parse_name(&e.file_name().to_string_lossy()).map(|p| (p, e.path())))
        .filter_map(|(_, p)| std::fs::read_to_string(p).ok().and_then(|t| Snapshot::decode(&t)))
        .collect();
    snaps.sort_by_key(|s| s.ts);
    snaps
}

pub fn list() -> Vec<Snapshot> {
    list_in(&dir())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::perf::metric::{Metric, Reading};

    #[test]
    fn names_round_trip() {
        assert_eq!(before_name(42), "before-42.json");
        assert_eq!(after_name(42), "after-42.json");
        assert_eq!(parse_name("before-42.json"), Some((false, 42)));
        assert_eq!(parse_name("after-42.json"), Some((true, 42)));
        assert_eq!(parse_name("before-x.json"), None);
        assert_eq!(parse_name("other.json"), None);
        assert_eq!(parse_name("before-42.txt"), None);
    }

    #[test]
    fn save_and_list_keep_snapshots() {
        let d = std::env::temp_dir().join(format!("winforge-perf-store-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let mut a = Snapshot::new(100);
        a.set(Metric::IdleCpuPct, Reading::Value(7.5));
        save_in(&d, false, &a).unwrap();
        save_in(&d, true, &a).unwrap();
        std::fs::write(d.join("junk.txt"), "x").unwrap();
        std::fs::write(d.join("after-300.json"), "broken").unwrap();
        let list = list_in(&d);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].ts, 100);
        assert_eq!(list[0].get(Metric::IdleCpuPct).value(), Some(7.5));
        assert_eq!(list[1].get(Metric::IdleCpuPct).value(), Some(7.5));
        let _ = std::fs::remove_dir_all(&d);
    }
}
