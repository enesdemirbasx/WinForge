//! Pure rules for `recover` (M16): which Winlogon `Shell` values are WinRust's own, and which security policy
//! switches count as turned off. `std` only, so the test target `installer-recover` runs without elevation.

/// Is this Winlogon `Shell` value one of our programs (and so safe to remove)?
pub(crate) fn shell_is_ours(v: &str) -> bool {
    let l = v.trim().trim_matches('"').to_ascii_lowercase();
    l.ends_with("rs-shell.exe") || l.ends_with("rust-explorer.exe")
}

/// Labels of the security switches found turned off (SmartScreen's value 0 means off; Defender's 1 means disabled).
pub(crate) fn disabled_switches(vals: &[(&'static str, Option<u32>)]) -> Vec<&'static str> {
    vals.iter()
        .filter(|(label, v)| match *label {
            "SmartScreen" => *v == Some(0),
            _ => *v == Some(1),
        })
        .map(|(l, _)| *l)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_our_shells_are_replaced() {
        assert!(shell_is_ours(r#""C:\Program Files\WinRust\rs-shell\rs-shell.exe""#));
        assert!(shell_is_ours("rust-explorer.exe"));
        assert!(!shell_is_ours("explorer.exe"));
        assert!(!shell_is_ours(""));
        assert!(!shell_is_ours("C:\\other\\shell.exe"));
    }

    #[test]
    fn only_switches_turned_off_are_reported() {
        assert!(disabled_switches(&[("Defender", None), ("SmartScreen", None)]).is_empty());
        assert_eq!(disabled_switches(&[("Defender", Some(0)), ("SmartScreen", Some(1))]), Vec::<&str>::new());
        assert_eq!(disabled_switches(&[("Defender", Some(1))]), vec!["Defender"]);
        assert_eq!(disabled_switches(&[("SmartScreen", Some(0))]), vec!["SmartScreen"]);
    }
}
