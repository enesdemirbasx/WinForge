//! The ten groups components are shown under on the installer's desktop, and which group a component belongs to.
//! Pure: tested on its own (`[[test]] installer-groups`); the translated titles live in `status.rs`.

/// How many groups there are; ids 0..GROUPS-1.
pub const GROUPS: usize = 10;

/// Ids, in the order they appear.
pub const SHELL: u8 = 0;
pub const DESKTOP: u8 = 1;
pub const FILES: u8 = 2;
pub const SEARCH: u8 = 3;
pub const SYSTEM: u8 = 4;
pub const PERFORMANCE: u8 = 5;
pub const TOOLS: u8 = 6;
pub const PERSONAL: u8 = 7;
pub const UTILITIES: u8 = 8;
pub const EXTENSIONS: u8 = 9;

/// The group of a component, by its name in the PLUGINS table.
pub fn group_of(name: &str) -> u8 {
    match name {
        "topbar" | "rs-shell" => SHELL,
        "rust-explorer" | "rust-explorer-app" => FILES,
        "rust-search" => SEARCH,
        "rtaskmgr-win32" | "rust-settings" | "rust-shortcuts" | "wiztree" => SYSTEM,
        "debloat" | "purge" => PERFORMANCE,
        "wintools" => TOOLS,
        "photoview" | "mediaforge" => UTILITIES,
        _ => EXTENSIONS,
    }
}

/// Whether the component runs a process of its own once installed (bar, shell, search, task manager, tools).
/// Unknown names count as yes: the manager then shows Running or Stopped instead of claiming Installed.
pub fn is_daemon(name: &str) -> bool {
    !matches!(name, "rust-shortcuts" | "rust-explorer-app" | "photoview" | "mediaforge" | "wiztree" | "purge")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plugin_names() -> Vec<&'static str> {
        let table = include_str!("../plugins.rs").split_once("const PLUGINS").unwrap().1;
        table.lines().filter_map(|l| l.trim().strip_prefix("name: ")).map(|n| match n.split(',').next().unwrap() {
            "RUST_EXPLORER" => "rust-explorer",
            quoted => quoted.trim_matches('"'),
        }).collect()
    }

    #[test]
    fn every_component_lands_in_a_known_group() {
        let names = plugin_names();
        assert!(names.len() >= 12, "the PLUGINS table was not read: {names:?}");
        for n in names {
            assert!((group_of(n) as usize) < GROUPS, "{n} has no group");
        }
    }

    #[test]
    fn the_mapping_matches_the_table() {
        assert_eq!(group_of("topbar"), SHELL);
        assert_eq!(group_of("rust-explorer"), FILES);
        assert_eq!(group_of("rust-search"), SEARCH);
        assert_eq!(group_of("wintools"), TOOLS);
        assert_eq!(group_of("debloat"), PERFORMANCE);
        assert_eq!(group_of("something-new"), EXTENSIONS);
        assert!(is_daemon("topbar") && is_daemon("something-new"));
        assert!(!is_daemon("wiztree") && !is_daemon("purge"));
        assert_eq!(group_of("mediaforge"), UTILITIES);
        assert!(!is_daemon("mediaforge"));
    }
}
