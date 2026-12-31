//! Pure rules for `recover` (M16): which Winlogon `Shell` values are WinForge's own, and which security policy
//! switches count as turned off. `std` only, so the test target `installer-recover` runs without elevation.

/// Defender real-time protection policy, Defender itself, and SmartScreen's policy switch (0 = off). Recovery only
/// reads these: it never disables or re-enables Windows security, and Firewall is not among them.
pub(crate) const SECURITY: [(&str, &str, &str); 3] = [
    (r"HKLM\SOFTWARE\Policies\Microsoft\Windows Defender\Real-Time Protection", "DisableRealtimeMonitoring", "Defender real-time protection"),
    (r"HKLM\SOFTWARE\Policies\Microsoft\Windows Defender", "DisableAntiSpyware", "Defender"),
    (r"HKLM\SOFTWARE\Policies\Microsoft\Windows\System", "EnableSmartScreen", "SmartScreen"),
];

/// Is this Winlogon `Shell` value one of our programs (and so safe to remove)?
pub(crate) fn shell_is_ours(v: &str) -> bool {
    let l = v.trim().trim_matches('"').to_ascii_lowercase();
    l.ends_with("rs-shell.exe") || l.ends_with("rust-explorer.exe")
}

/// Where the last recovery report is kept, so the task manager can show it: `%ProgramData%\WinForge\recover-report.txt`.
pub(crate) fn report_path(program_data: &str) -> String {
    format!(r"{program_data}\WinForge\recover-report.txt")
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
        assert!(shell_is_ours(r#""C:\Program Files\WinForge\rs-shell\rs-shell.exe""#));
        assert!(shell_is_ours("rust-explorer.exe"));
        assert!(!shell_is_ours("explorer.exe"));
        assert!(!shell_is_ours(""));
        assert!(!shell_is_ours("C:\\other\\shell.exe"));
    }

    #[test]
    fn the_report_lives_under_program_data() {
        assert_eq!(report_path(r"C:\ProgramData"), r"C:\ProgramData\WinForge\recover-report.txt");
    }

    #[test]
    fn recovery_checks_defender_and_smartscreen_switches_only_never_firewall() {
        assert_eq!(SECURITY.len(), 3);
        for (key, name, label) in SECURITY {
            assert!(key.starts_with("HKLM\\"), "{key}");
            assert!(!key.to_ascii_lowercase().contains("firewall") && !name.to_ascii_lowercase().contains("firewall"), "{key}\\{name}");
            assert!(!label.to_ascii_lowercase().contains("firewall"), "{label}");
        }
        let labels: Vec<&str> = SECURITY.iter().map(|(_, _, l)| *l).collect();
        assert_eq!(labels, ["Defender real-time protection", "Defender", "SmartScreen"]);
    }

    #[test]
    fn only_switches_turned_off_are_reported() {
        assert!(disabled_switches(&[("Defender", None), ("SmartScreen", None)]).is_empty());
        assert_eq!(disabled_switches(&[("Defender", Some(0)), ("SmartScreen", Some(1))]), Vec::<&str>::new());
        assert_eq!(disabled_switches(&[("Defender", Some(1))]), vec!["Defender"]);
        assert_eq!(disabled_switches(&[("SmartScreen", Some(0))]), vec!["SmartScreen"]);
    }
}
