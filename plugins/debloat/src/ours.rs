//! M16: an undo only puts back what debloat itself wrote. A value the user changed after the run is left alone.
//! Pure rules over `probe::Val` and the catalog; unit tested.

use crate::catalog::regs;
use crate::probe::Val;
use winforge_common::tweaks::{bg_regs, ntfs_regs, vbs_regs};

/// What an undo should do with one journal entry.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// Still holds what debloat wrote: restore the old value.
    Restore,
    /// Already holds the old value: nothing to do.
    AlreadyOld,
    /// Someone changed it after the run: leave it alone.
    LeaveAlone,
}

/// Registry value: `applied` is the DWORD debloat wrote, `previous` the journal's old value ("-" = absent).
pub(crate) fn reg_verdict(current: &Val, applied: u32, previous: &str) -> Verdict {
    let old = previous.parse::<u32>().ok();
    match current {
        Val::Dword(d) if *d == applied => Verdict::Restore,
        Val::Dword(d) if old == Some(*d) => Verdict::AlreadyOld,
        Val::Missing if previous == "-" => Verdict::AlreadyOld,
        _ => Verdict::LeaveAlone,
    }
}

/// Service start mode: debloat always wrote `disabled`; `previous` is the mode it found.
pub(crate) fn svc_verdict(current: Option<&str>, previous: &str) -> Verdict {
    match current {
        Some("disabled") if previous != "disabled" => Verdict::Restore,
        Some(m) if m == previous => Verdict::AlreadyOld,
        None => Verdict::Restore,
        _ => Verdict::LeaveAlone,
    }
}

/// The DWORD debloat sets for this registry value, from the catalog; legacy `SubscribedContent-..Value` names map
/// to the `Enabled` value Windows reads (same rule as `undo::known`).
pub(crate) fn applied_reg_data(key: &str, value: &str) -> Option<u32> {
    let legacy = value.replace("Value", "Enabled");
    let name = if value.starts_with("SubscribedContent-") && value.ends_with("Value") { legacy.as_str() } else { value };
    regs()
        .into_iter()
        .chain(ntfs_regs())
        .chain(bg_regs())
        .chain(vbs_regs())
        .find(|r| r.0.eq_ignore_ascii_case(key) && r.1.eq_ignore_ascii_case(name))
        .map(|r| r.2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_still_holding_our_data_is_restored() {
        assert_eq!(reg_verdict(&Val::Dword(1), 1, "0"), Verdict::Restore);
        assert_eq!(reg_verdict(&Val::Dword(1), 1, "-"), Verdict::Restore);
    }

    #[test]
    fn a_value_already_old_or_absent_is_left_as_is() {
        assert_eq!(reg_verdict(&Val::Dword(0), 1, "0"), Verdict::AlreadyOld);
        assert_eq!(reg_verdict(&Val::Missing, 1, "-"), Verdict::AlreadyOld);
    }

    #[test]
    fn a_value_the_user_changed_later_is_not_touched() {
        assert_eq!(reg_verdict(&Val::Dword(2), 1, "0"), Verdict::LeaveAlone);
        assert_eq!(reg_verdict(&Val::Other, 1, "0"), Verdict::LeaveAlone);
        assert_eq!(reg_verdict(&Val::Missing, 1, "0"), Verdict::LeaveAlone);
    }

    #[test]
    fn a_service_disabled_by_us_is_put_back_but_one_changed_later_is_not() {
        assert_eq!(svc_verdict(Some("disabled"), "demand"), Verdict::Restore);
        assert_eq!(svc_verdict(Some("demand"), "demand"), Verdict::AlreadyOld);
        assert_eq!(svc_verdict(Some("auto"), "demand"), Verdict::LeaveAlone);
        assert_eq!(svc_verdict(None, "demand"), Verdict::Restore);
    }

    #[test]
    fn the_catalog_gives_the_data_we_wrote() {
        assert!(applied_reg_data(r"HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection", "AllowTelemetry").is_some());
        assert_eq!(applied_reg_data(r"HKLM\SOFTWARE\No\Such", "Value"), None);
    }
}
