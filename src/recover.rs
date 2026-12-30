//! M16 recovery: `plugin-launcher recover --yes` (also reachable from the Task Manager's Center page).
//! What it does, in order:
//! 1. rolls back every installed plugin (the journals give Windows back its old values; a value the user changed stays);
//! 2. removes a WinRust shell left in Winlogon and makes sure Explorer is the shell with its taskbar again, so the
//!    desktop is never left unreachable;
//! 3. reports Defender / SmartScreen switches that someone turned off — read only, recovery never disables security.
use crate::*;

const WINLOGON: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon";
/// Defender real-time protection policy, Defender itself, and SmartScreen's policy switch (0 = off).
const SECURITY: [(&str, &str, &str); 3] = [
    (r"HKLM\SOFTWARE\Policies\Microsoft\Windows Defender\Real-Time Protection", "DisableRealtimeMonitoring", "Defender real-time protection"),
    (r"HKLM\SOFTWARE\Policies\Microsoft\Windows Defender", "DisableAntiSpyware", "Defender"),
    (r"HKLM\SOFTWARE\Policies\Microsoft\Windows\System", "EnableSmartScreen", "SmartScreen"),
];

#[path = "recover_rules.rs"]
mod rules;
use rules::{disabled_switches, report_path, shell_is_ours};

/// Best effort: keep the report for the task manager's Recovery row.
fn save_report(text: &str) {
    let base = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into());
    let path = report_path(&base);
    if let Some(dir) = std::path::Path::new(&path).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, text);
}

fn security_note() -> String {
    let vals: Vec<(&'static str, Option<u32>)> = SECURITY.iter().map(|(key, name, label)| (*label, winrust_common::reg::get_dword(key, name))).collect();
    let off = disabled_switches(&vals);
    if off.is_empty() {
        t!("Безопасность Windows: переключатели не тронуты.", "Windows security: the switches are untouched.", ar: "أمان Windows: لم تُمسّ المفاتيح.", ja: "Windows のセキュリティ: スイッチは変更されていません。", pt: "Segurança do Windows: as opções não foram alteradas.", zh: "Windows 安全：开关未被改动。", es: "Seguridad de Windows: los interruptores no se tocaron.", de: "Windows-Sicherheit: Die Schalter sind unverändert.", fr: "Sécurité Windows : les interrupteurs sont intacts.", tr: "Windows güvenliği: anahtarlara dokunulmadı.", tw: "Windows 安全性：開關未被改動。", uk: "Безпека Windows: перемикачі не змінено.", pl: "Zabezpieczenia Windows: przełączniki są nietknięte.").to_string()
    } else {
        tf!("ВНИМАНИЕ: выключено в реестре — {}. Восстановление не меняет безопасность: включите вручную в «Безопасность Windows».", "WARNING: turned off in the registry - {}. Recovery does not change security: turn it back on yourself in Windows Security.", ar: "تحذير: مُعطّل في السجل - {}. الاستعادة لا تغيّر الأمان: أعد تشغيله يدويًا في «أمان Windows».", ja: "警告: レジストリで無効 — {}。復元はセキュリティを変更しません。「Windows セキュリティ」で手動で戻してください。", pt: "AVISO: desativado no registro - {}. A recuperação não altera a segurança: reative você mesmo em Segurança do Windows.", zh: "警告：注册表中已关闭——{}。恢复不会更改安全设置：请在“Windows 安全中心”中自行重新开启。", es: "AVISO: desactivado en el registro: {}. La recuperación no cambia la seguridad: vuelve a activarlo tú en Seguridad de Windows.", de: "WARNUNG: in der Registry deaktiviert – {}. Die Wiederherstellung ändert die Sicherheit nicht: aktiviere es selbst in Windows-Sicherheit.", fr: "AVERTISSEMENT : désactivé dans le registre — {}. Le rétablissement ne modifie pas la sécurité : réactivez-le vous-même dans Sécurité Windows.", tr: "UYARI: kayıt defterinde kapatılmış — {}. Kurtarma güvenliği değiştirmez: Windows Güvenliği'nde kendiniz açın.", tw: "警告：登錄中已關閉——{}。復原不會變更安全性：請在「Windows 安全性」中自行重新開啟。", uk: "УВАГА: вимкнено в реєстрі — {}. Відновлення не змінює безпеку: увімкніть вручну в «Безпека Windows».", pl: "UWAGA: wyłączone w rejestrze — {}. Przywracanie nie zmienia zabezpieczeń: włącz samodzielnie w „Zabezpieczeniach Windows”.", off.join(", "))
    }
}

/// Drops a WinRust shell from HKCU/HKLM Winlogon and starts Explorer if no shell is up.
fn fix_shell() -> Result<(), String> {
    for root in ["HKCU", "HKLM"] {
        let key = format!(r"{root}\{WINLOGON}");
        if let Some(v) = winrust_common::reg::get_text(&key, "Shell") {
            if shell_is_ours(&v) && !winrust_common::reg::delete_value(&key, "Shell") {
                return Err(format!("{key}\\Shell"));
            }
        }
    }
    winrust_common::settings::ensure_explorer_shell();
    Ok(())
}

pub(crate) fn recover() -> Result<String, String> {
    let rollback = rollback();
    let shell = fix_shell();
    let security = security_note();
    let mut lines: Vec<String> = Vec::new();
    lines.push(match &rollback {
        Ok(m) => m.clone(),
        Err(e) => tf!("Ошибки восстановления: {}", "Recovery errors: {}", ar: "أخطاء الاستعادة: {}", ja: "復元のエラー: {}", pt: "Erros da recuperação: {}", zh: "恢复错误：{}", es: "Errores de recuperación: {}", de: "Fehler bei der Wiederherstellung: {}", fr: "Erreurs de rétablissement : {}", tr: "Kurtarma hataları: {}", tw: "復原錯誤：{}", uk: "Помилки відновлення: {}", pl: "Błędy przywracania: {}", e).to_string(),
    });
    lines.push(match shell {
        Ok(()) => t!("Проводник: оболочка Windows и панель задач восстановлены.", "Explorer: the Windows shell and taskbar are back.", ar: "المستكشف: عادت واجهة Windows وشريط المهام.", ja: "エクスプローラー: Windows のシェルとタスクバーが戻りました。", pt: "Explorer: a shell e a barra de tarefas do Windows estão de volta.", zh: "资源管理器：Windows 外壳和任务栏已恢复。", es: "Explorer: el shell y la barra de tareas de Windows están de vuelta.", de: "Explorer: Windows-Shell und Taskleiste sind wieder da.", fr: "Explorer : le shell et la barre des tâches Windows sont revenus.", tr: "Explorer: Windows kabuğu ve görev çubuğu geri geldi.", tw: "檔案總管：Windows 殼層與工作列已恢復。", uk: "Провідник: оболонку Windows і панель завдань відновлено.", pl: "Eksplorator: powłoka Windows i pasek zadań wróciły.").to_string(),
        Err(ref e) => tf!("Проводник не восстановлен: {}", "Explorer not restored: {}", ar: "لم يُستعد المستكشف: {}", ja: "エクスプローラーを復元できませんでした: {}", pt: "Explorer não restaurado: {}", zh: "资源管理器未恢复：{}", es: "Explorer no restaurado: {}", de: "Explorer nicht wiederhergestellt: {}", fr: "Explorer non rétabli : {}", tr: "Explorer geri yüklenemedi: {}", tw: "檔案總管未恢復：{}", uk: "Провідник не відновлено: {}", pl: "Eksploratora nie przywrócono: {}", e),
    });
    lines.push(security);
    save_report(&lines.join("\n"));
    if rollback.is_err() || shell.is_err() { Err(lines.join("\n")) } else { Ok(lines.join("\n")) }
}
