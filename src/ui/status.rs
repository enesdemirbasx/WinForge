//! What the window says about the machine and the components: the preflight strip and, below it, the tooltip on a blocked component.
use super::*;

/// One line under the headline: Windows build, free space, and a warning when something does not fit.
pub(crate) fn strip() -> String {
    let i = preflight::cached();
    let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
    let os = tf!("Windows {}.{} · свободно {} ГБ на {} · ", "Windows {}.{} · {} GB free on {} · ", ja: "Windows {}.{} · 空き {} GB ({}): ", pt: "Windows {}.{} · {} GB livres em {} · ", zh: "Windows {}.{} · {} GB 可用（{}）· ", es: "Windows {}.{} · {} GB libres en {} · ", tw: "Windows {}.{} · {} GB 可用（{}）· ", uk: "Windows {}.{} · вільно {} ГБ на {} · ", tr: "Windows {}.{} · {} üzerinde {} GB boş · ", pl: "Windows {}.{} · wolne {} GB na {} · ", i.os_major, i.os_build, i.free_mb / 1024, drive);
    let tail = match i.blocker() {
        1 => t!("Windows слишком старый: нужна сборка 17763 или новее", "Windows is too old: build 17763 or newer is needed", ja: "Windows が古すぎます: ビルド 17763 以降が必要です", pt: "O Windows é antigo demais: é necessária a compilação 17763 ou mais recente", zh: "Windows 版本过旧：需要 17763 或更高版本", es: "Windows es demasiado antiguo: se necesita la compilación 17763 o posterior", tw: "Windows 版本過舊：需要 17763 或更新的組建", uk: "Windows застарий: потрібна збірка 17763 або новіша", tr: "Windows çok eski: 17763 veya daha yeni derleme gerekli", pl: "Windows jest za stary: wymagana kompilacja 17763 lub nowsza"),
        2 => t!("Нужна 64-битная Windows", "64-bit Windows is needed", ja: "64 ビットの Windows が必要です", pt: "É necessário um Windows de 64 bits", zh: "需要 64 位 Windows", es: "Se necesita Windows de 64 bits", tw: "需要 64 位元 Windows", uk: "Потрібен 64-бітний Windows", tr: "64 bit Windows gerekli", pl: "Wymagany jest 64-bitowy Windows"),
        3 => t!("Мало места на системном диске: нужно не меньше 150 МБ", "Not enough free space on the system drive: at least 150 MB is needed", ja: "システム ドライブの空き容量が不足しています: 150 MB 以上必要です", pt: "Pouco espaço livre na unidade do sistema: é necessário pelo menos 150 MB", zh: "系统驱动器可用空间不足：至少需要 150 MB", es: "Poco espacio libre en la unidad del sistema: se necesitan al menos 150 MB", tw: "系統磁碟機可用空間不足：至少需要 150 MB", uk: "Мало місця на системному диску: потрібно щонайменше 150 МБ", tr: "Sistem sürücüsünde yeterli boş alan yok: en az 150 MB gerekli", pl: "Za mało miejsca na dysku systemowym: potrzeba co najmniej 150 MB"),
        4 => t!("Нет прав администратора", "Not an administrator", ja: "管理者権限がありません", pt: "Sem direitos de administrador", zh: "没有管理员权限", es: "Sin permisos de administrador", tw: "沒有系統管理員權限", uk: "Немає прав адміністратора", tr: "Yönetici izni yok", pl: "Brak uprawnień administratora"),
        _ => t!("Готово к установке", "Ready to install", ja: "インストールの準備ができています", pt: "Pronto para instalar", zh: "可以安装", es: "Listo para instalar", tw: "可以安裝", uk: "Готово до встановлення", tr: "Kuruluma hazır", pl: "Gotowe do instalacji"),
    };
    format!("{os}{tail}")
}
