//! Automatic updates without a UAC prompt: a scheduled task runs `WinForge.exe autoupdate watch` as SYSTEM every hour.
//! It reads the latest release's signed manifest (manifest.rs), downloads only the exes whose hash differs from the
//! installed copy, checks each against the manifest and swaps it in. Nothing new is installed and no setting is changed:
//! only files that are already in Program Files get replaced.
//!
//! A running exe cannot be overwritten but can be renamed: the old one becomes `<name>.exe.old` (deleted on the next run)
//! and the new one is used from the program's next start (sign-in, reboot, or when rs-shell restarts it).
use crate::*;
mod engine;
mod manifest;
mod schedule;
pub(crate) mod swap;
use engine::{ReleaseConfig, ReleaseTransport, apply_targets, check_release, combine_outcomes, available_version, needs_update, place_own};
use i18n::install::{ARP_KEY as ARP, autoupdate_enabled, home, self_exe, version_file};
use manifest::{marker_outdated, sha256_hex, ver};

/// The owner's ed25519 public key (`winforge-sign keygen`). The private half never enters the repository.
const KEY: &str = include_str!("../../update-key.pub");
pub(crate) const BASE: &str = i18n::install::RELEASE_BASE;
const TASK: &str = "WinForge-update";
const UPDATER_LNK: &str = "WinForge Updater";

mod apply;
mod channel;
mod history;
mod locks;
mod net;
mod proxy;
mod settings;
mod release_targets;
mod stage2;
mod watch;

/// A registry write failed (no administrator rights, or the key is read-only).
pub(super) fn reg_failed() -> String {
    t!("Не удалось сохранить настройку обновлений в реестре", "Could not save the update setting to the registry", ar: "تعذر حفظ إعداد التحديث في السجل", ja: "更新設定をレジストリに保存できませんでした", pt: "Não foi possível salvar a configuração de atualização no registro", zh: "无法将更新设置保存到注册表", es: "No se pudo guardar la configuración de actualización en el registro", de: "Update-Einstellung konnte nicht in der Registrierung gespeichert werden", fr: "Impossible d’enregistrer le paramètre de mise à jour dans le registre", tr: "Güncelleme ayarı kayıt defterine kaydedilemedi", tw: "無法將更新設定儲存到登錄檔", ko: "업데이트 설정을 레지스트리에 저장할 수 없습니다", uk: "Не вдалося зберегти налаштування оновлень у реєстрі", pl: "Nie udało się zapisać ustawienia aktualizacji w rejestrze").to_string()
}

use apply::*;
use channel::*;
use locks::*;
use settings::*;
use release_targets::*;
use stage2::*;
use watch::*;

pub(crate) use apply::{autoupdate, autoupdate_apply, autoupdate_selected};
pub(crate) use channel::{set_update_channel, update_channel};
pub(crate) use history::{UpdateLog, format_time_local, history_file, load as load_history};
pub(crate) use net::metered_connection;
pub(crate) use settings::{
    manual_check, probe_latest, set_autoupdate, set_notify_only, sync_updater_presence,
    tracked_version, updater_sync,
};
pub(crate) use release_targets::StaleCheck;
pub(crate) use watch::{
    NEWER, autoupdate_watch, current, internet_online, look_for_update, NOTIFY_SUPPRESSED,
};
