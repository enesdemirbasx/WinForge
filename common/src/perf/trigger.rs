//! Optional automatic profile switching (M7): a game process starts → the game profile; on battery → the battery
//! profile; when neither holds → back to Default. Off by default (`Triggers::default().enabled == false`).
use super::profile::{ProfileId, Triggers};
use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

/// Executable names (lower case) that count as "a game is running". Only a hint: the trigger is off unless the
/// person turns it on, and a program not on this list simply does not start the game profile.
pub const GAME_EXES: &[&str] = &[
    "wow.exe",
    "league of legends.exe",
    "cs2.exe",
    "valorant.exe",
    "dota2.exe",
    "gta5.exe",
    "cyberpunk2077.exe",
    "eldenring.exe",
    "fortniteclient-win64-shipping.exe",
    "r5apex.exe",
    "destiny2.exe",
    "rustclient.exe",
    "overwatch.exe",
    "tslgame.exe",
    "rdr2.exe",
    "bg3.exe",
    "genshinimpact.exe",
    "starrail.exe",
    "minecraft.exe",
];

/// True when any listed process name is one of `GAME_EXES` (case-insensitive).
pub fn game_running(names: &[String]) -> bool {
    names.iter().any(|n| GAME_EXES.iter().any(|g| g.eq_ignore_ascii_case(n.trim())))
}

/// True on battery power; an unknown power state counts as "not on battery".
pub fn on_battery() -> bool {
    let mut s: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    unsafe { GetSystemPowerStatus(&mut s) != 0 && s.ACLineStatus == 0 }
}

/// The profile to switch to now, or None to leave the active one alone.
pub fn decide(t: &Triggers, gaming: bool, battery: bool, active: ProfileId) -> Option<ProfileId> {
    if !t.enabled {
        return None;
    }
    let want = if gaming {
        Some(t.game)
    } else if battery {
        Some(t.battery)
    } else {
        None
    };
    match want {
        Some(p) if p != active => Some(p),
        None if active == t.game || active == t.battery => Some(ProfileId::Default),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on() -> Triggers {
        Triggers { enabled: true, ..Triggers::default() }
    }

    #[test]
    fn disabled_trigger_never_switches() {
        let t = Triggers::default();
        assert_eq!(decide(&t, true, true, ProfileId::Default), None);
    }

    #[test]
    fn game_and_battery_switch_and_come_back() {
        let t = on();
        assert_eq!(decide(&t, true, false, ProfileId::Default), Some(ProfileId::Gaming));
        assert_eq!(decide(&t, true, true, ProfileId::Default), Some(ProfileId::Gaming), "game wins on battery");
        assert_eq!(decide(&t, true, false, ProfileId::Gaming), None);
        assert_eq!(decide(&t, false, true, ProfileId::Default), Some(ProfileId::PowerSaving));
        assert_eq!(decide(&t, false, true, ProfileId::Gaming), Some(ProfileId::PowerSaving), "game closed while unplugged");
        assert_eq!(decide(&t, false, false, ProfileId::Gaming), Some(ProfileId::Default));
        assert_eq!(decide(&t, false, false, ProfileId::PowerSaving), Some(ProfileId::Default));
        assert_eq!(decide(&t, false, false, ProfileId::Default), None);
        assert_eq!(decide(&t, false, false, ProfileId::Work), None, "a profile picked by hand stays");
    }

    #[test]
    fn game_running_is_case_insensitive() {
        assert!(game_running(&["explorer.exe".into(), "CS2.EXE".into()]));
        assert!(game_running(&[" wow.exe ".into()]));
        assert!(!game_running(&["notepad.exe".into()]));
        assert!(!game_running(&[]));
    }
}
