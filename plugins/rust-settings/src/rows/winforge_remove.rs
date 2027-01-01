//! Removing WinForge itself from Settings: runs `WinForge.exe rollback --yes` elevated and reports the outcome.

use super::winforge_apply::{ElevatedErr, run_elevated_hidden};
use super::*;

/// Uninstalls the installed WinForge under Program Files\WinForge. Asks UAC; on success Settings closes itself.
pub(crate) fn remove_winforge(hwnd: HWND) {
    let exe = winforge_common::install::self_exe();
    if !exe.is_file() {
        let msg = t!("WinForge не установлен в Program Files\\WinForge", "WinForge is not installed under Program Files\\WinForge", ar: "WinForge غير مثبت في Program Files\\WinForge", ja: "WinForge は Program Files\\WinForge にインストールされていません", pt: "WinForge não está instalado em Program Files\\WinForge", zh: "WinForge 未安装到 Program Files\\WinForge", es: "WinForge no está instalado en Program Files\\WinForge", de: "WinForge ist nicht unter Program Files\\WinForge installiert", fr: "WinForge n’est pas installé dans Program Files\\WinForge", tr: "WinForge, Program Files\\WinForge altında yüklü değil", tw: "WinForge 未安裝於 Program Files\\WinForge", ko: "WinForge가 Program Files\\WinForge에 설치되어 있지 않습니다", uk: "WinForge не встановлено в Program Files\\WinForge", pl: "WinForge nie jest zainstalowany w Program Files\\WinForge");
        unsafe { MessageBoxW(hwnd, wide(msg).as_ptr(), wide("WinForge").as_ptr(), MB_ICONWARNING | MB_OK) };
        return;
    }
    let owner = hwnd as isize;
    std::thread::spawn(move || {
        let (msg, icon) = match run_elevated_hidden(&exe, "rollback --yes") {
            Ok(0) => (t!("WinForge удалён", "WinForge was uninstalled", ar: "أُزيل WinForge", ja: "WinForge をアンインストールしました", pt: "WinForge foi desinstalado", zh: "WinForge 已卸载", es: "WinForge se ha desinstalado", de: "WinForge wurde deinstalliert", fr: "WinForge a été désinstallé", tr: "WinForge kaldırıldı", tw: "WinForge 已解除安裝", ko: "WinForge가 제거되었습니다", uk: "WinForge видалено", pl: "WinForge został odinstalowany").to_string(), MB_ICONINFORMATION),
            Ok(code) => (tf!("Удаление завершено с кодом {code}; часть компонентов могла остаться", "Uninstall finished with code {code}; some parts may remain", ar: "اكتمل إلغاء التثبيت بالرمز {code}؛ قد تبقى بعض المكونات", ja: "アンインストールはコード {code} で終了しました。一部が残っている可能性があります", pt: "Desinstalação concluída com código {code}; alguns componentes podem permanecer", zh: "卸载已完成，代码 {code}；部分组件可能仍然存在", es: "Desinstalación finalizada con código {code}; pueden quedar algunos componentes", de: "Deinstallation mit Code {code} beendet; einige Teile können zurückbleiben", fr: "Désinstallation terminée avec le code {code} ; certains éléments peuvent subsister", tr: "Kaldırma {code} koduyla tamamlandı; bazı bileşenler kalmış olabilir", tw: "解除安裝已結束，代碼 {code}；部分元件可能仍然存在", ko: "제거가 코드 {code}(으)로 종료되었습니다. 일부 구성 요소가 남아 있을 수 있습니다", uk: "Видалення завершено з кодом {code}; частина компонентів могла залишитися", pl: "Odinstalowanie zakończone kodem {code}; niektóre elementy mogły pozostać"), MB_ICONWARNING),
            Err(ElevatedErr::Canceled) => (t!("Отменено: для удаления нужны права администратора", "Canceled: administrator rights are needed to uninstall", ar: "أُلغي: يلزم امتلاك صلاحيات المسؤول لإلغاء التثبيت", ja: "キャンセルされました: アンインストールには管理者権限が必要です", pt: "Cancelado: são necessários direitos de administrador para desinstalar", zh: "已取消：卸载需要管理员权限", es: "Cancelado: se necesitan permisos de administrador para desinstalar", de: "Abgebrochen: Zum Deinstallieren sind Administratorrechte nötig", fr: "Annulé : des droits d’administrateur sont nécessaires pour désinstaller", tr: "İptal edildi: kaldırmak için yönetici izni gerekiyor", tw: "已取消：解除安裝需要系統管理員權限", ko: "취소됨: 제거하려면 관리자 권한이 필요합니다", uk: "Скасовано: для видалення потрібні права адміністратора", pl: "Anulowano: do odinstalowania potrzebne są uprawnienia administratora").to_string(), MB_ICONWARNING),
            Err(_) => (t!("Не удалось запустить удаление WinForge", "Could not start uninstalling WinForge", ar: "تعذّر بدء إلغاء تثبيت WinForge", ja: "WinForge のアンインストールを開始できませんでした", pt: "Não foi possível iniciar a desinstalação do WinForge", zh: "无法开始卸载 WinForge", es: "No se pudo iniciar la desinstalación de WinForge", de: "Die Deinstallation von WinForge konnte nicht gestartet werden", fr: "Impossible de démarrer la désinstallation de WinForge", tr: "WinForge kaldırma işlemi başlatılamadı", tw: "無法開始解除安裝 WinForge", ko: "WinForge 제거를 시작할 수 없습니다", uk: "Не вдалося запустити видалення WinForge", pl: "Nie można rozpocząć odinstalowywania WinForge").to_string(), MB_ICONWARNING),
        };
        unsafe {
            MessageBoxW(std::ptr::null_mut(), wide(&msg).as_ptr(), wide("WinForge").as_ptr(), icon | MB_OK);
            PostMessageW(owner as HWND, WM_CLOSE, 0, 0);
        }
    });
}
