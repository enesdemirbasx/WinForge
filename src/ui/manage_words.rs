//! Texts of the manager panel (1.5): component states and history actions in the 13 interface languages.
use crate::*;

pub(crate) fn word(key: &str) -> &'static str {
    match key {
        "running" => t!("Работает", "Running", ar: "قيد التشغيل", ja: "実行中", pt: "Em execução", zh: "正在运行", es: "En ejecución", de: "Läuft", fr: "En cours", tr: "Çalışıyor", tw: "執行中", uk: "Працює", pl: "Działa"),
        "stopped" => t!("Остановлен", "Stopped", ar: "متوقف", ja: "停止中", pt: "Parado", zh: "已停止", es: "Detenido", de: "Gestoppt", fr: "Arrêté", tr: "Durduruldu", tw: "已停止", uk: "Зупинено", pl: "Zatrzymany"),
        "installed" => t!("Установлен", "Installed", ar: "مثبّت", ja: "インストール済み", pt: "Instalado", zh: "已安装", es: "Instalado", de: "Installiert", fr: "Installé", tr: "Yüklü", tw: "已安裝", uk: "Встановлено", pl: "Zainstalowany"),
        "disabled" => t!("Отключён", "Disabled", ar: "معطّل", ja: "無効", pt: "Desativado", zh: "已禁用", es: "Desactivado", de: "Deaktiviert", fr: "Désactivé", tr: "Kapalı", tw: "已停用", uk: "Вимкнено", pl: "Wyłączony"),
        _ => t!("Не установлен", "Not installed", ar: "غير مثبّت", ja: "未インストール", pt: "Não instalado", zh: "未安装", es: "No instalado", de: "Nicht installiert", fr: "Non installé", tr: "Yüklü değil", tw: "未安裝", uk: "Не встановлено", pl: "Niezainstalowany"),
    }
}

pub(crate) fn action_word(a: &str) -> &'static str {
    match a {
        "install" => t!("Установка", "Install", ar: "تثبيت", ja: "インストール", pt: "Instalação", zh: "安装", es: "Instalación", de: "Installation", fr: "Installation", tr: "Kurulum", tw: "安裝", uk: "Встановлення", pl: "Instalacja"),
        "update" => t!("Обновление", "Update", ar: "تحديث", ja: "更新", pt: "Atualização", zh: "更新", es: "Actualización", de: "Aktualisierung", fr: "Mise à jour", tr: "Güncelleme", tw: "更新", uk: "Оновлення", pl: "Aktualizacja"),
        "remove" => t!("Удаление", "Remove", ar: "إزالة", ja: "削除", pt: "Remoção", zh: "移除", es: "Eliminación", de: "Entfernung", fr: "Suppression", tr: "Kaldırma", tw: "移除", uk: "Видалення", pl: "Usuwanie"),
        "change" => t!("Изменение", "Change", ar: "تغيير", ja: "変更", pt: "Alteração", zh: "更改", es: "Cambio", de: "Änderung", fr: "Modification", tr: "Değişiklik", tw: "變更", uk: "Зміна", pl: "Zmiana"),
        "rollback" => t!("Откат", "Rollback", ar: "تراجع", ja: "ロールバック", pt: "Reversão", zh: "回滚", es: "Reversión", de: "Rücknahme", fr: "Restauration", tr: "Geri alma", tw: "還原", uk: "Відкат", pl: "Wycofanie"),
        "enable" => t!("Включение", "Enable", ar: "تفعيل", ja: "有効化", pt: "Ativação", zh: "启用", es: "Activación", de: "Aktivierung", fr: "Activation", tr: "Etkinleştirme", tw: "啟用", uk: "Увімкнення", pl: "Włączanie"),
        "disable" => t!("Отключение", "Disable", ar: "تعطيل", ja: "無効化", pt: "Desativação", zh: "禁用", es: "Desactivación", de: "Deaktivierung", fr: "Désactivation", tr: "Devre dışı bırakma", tw: "停用", uk: "Вимкнення", pl: "Wyłączanie"),
        _ => t!("Операция", "Action", ar: "إجراء", ja: "操作", pt: "Ação", zh: "操作", es: "Acción", de: "Aktion", fr: "Action", tr: "İşlem", tw: "動作", uk: "Дія", pl: "Działanie"),
    }
}

pub(crate) fn title_of(name: &str) -> &'static str {
    PLUGINS.iter().find(|p| p.name == name).map_or("", |p| p.title.get())
}
