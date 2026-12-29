//! What the window says about the machine and the components: the preflight strip and, below it, the tooltip on a blocked component.
use super::*;

use super::groups::{GROUPS, group_of};

/// The title of a group (1.4): the ten headings of the component list.
pub(crate) fn group_title(g: u8) -> &'static str {
    match g {
        0 => t!("Оболочка Windows", "Windows Shell", ar: "قشرة Windows", ja: "Windows シェル", pt: "Shell do Windows", zh: "Windows 外壳", es: "Shell de Windows", de: "Windows-Shell", fr: "Shell Windows", tr: "Windows Kabuğu", tw: "Windows 殼層", uk: "Оболонка Windows", pl: "Powłoka Windows"),
        1 => t!("Рабочий стол", "Desktop", ar: "سطح المكتب", ja: "デスクトップ", pt: "Área de Trabalho", zh: "桌面", es: "Escritorio", de: "Desktop", fr: "Bureau", tr: "Masaüstü", tw: "桌面", uk: "Робочий стіл", pl: "Pulpit"),
        2 => t!("Управление файлами", "File Management", ar: "إدارة الملفات", ja: "ファイル管理", pt: "Gerenciamento de arquivos", zh: "文件管理", es: "Gestión de archivos", de: "Dateiverwaltung", fr: "Gestion des fichiers", tr: "Dosya Yönetimi", tw: "檔案管理", uk: "Керування файлами", pl: "Zarządzanie plikami"),
        3 => t!("Поиск", "Search", ar: "البحث", ja: "検索", pt: "Pesquisa", zh: "搜索", es: "Búsqueda", de: "Suche", fr: "Recherche", tr: "Arama", tw: "搜尋", uk: "Пошук", pl: "Wyszukiwanie"),
        4 => t!("Управление системой", "System Management", ar: "إدارة النظام", ja: "システム管理", pt: "Gerenciamento do sistema", zh: "系统管理", es: "Administración del sistema", de: "Systemverwaltung", fr: "Gestion du système", tr: "Sistem Yönetimi", tw: "系統管理", uk: "Керування системою", pl: "Zarządzanie systemem"),
        5 => t!("Производительность", "Performance", ar: "الأداء", ja: "パフォーマンス", pt: "Desempenho", zh: "性能", es: "Rendimiento", de: "Leistung", fr: "Performances", tr: "Performans", tw: "效能", uk: "Продуктивність", pl: "Wydajność"),
        6 => t!("Инструменты Windows", "Windows Tools", ar: "أدوات Windows", ja: "Windows ツール", pt: "Ferramentas do Windows", zh: "Windows 工具", es: "Herramientas de Windows", de: "Windows-Tools", fr: "Outils Windows", tr: "Windows Araçları", tw: "Windows 工具", uk: "Засоби Windows", pl: "Narzędzia Windows"),
        7 => t!("Персонализация", "Personalization", ar: "التخصيص", ja: "個人用設定", pt: "Personalização", zh: "个性化", es: "Personalización", de: "Personalisierung", fr: "Personnalisation", tr: "Kişiselleştirme", tw: "個人化", uk: "Персоналізація", pl: "Personalizacja"),
        8 => t!("Утилиты", "Utilities", ar: "الأدوات المساعدة", ja: "ユーティリティ", pt: "Utilitários", zh: "实用工具", es: "Utilidades", de: "Dienstprogramme", fr: "Utilitaires", tr: "Yardımcı Programlar", tw: "公用程式", uk: "Утиліти", pl: "Narzędzia pomocnicze"),
        _ => t!("Расширения", "Extensions", ar: "الإضافات", ja: "拡張機能", pt: "Extensões", zh: "扩展", es: "Extensiones", de: "Erweiterungen", fr: "Extensions", tr: "Uzantılar", tw: "擴充功能", uk: "Розширення", pl: "Rozszerzenia"),
    }
}

/// A short heading above the topmost window of every group, so the desktop reads as ten lists.
pub(crate) unsafe fn paint_group_headings(ui: &Ui) {
    for g in 0..GROUPS as u8 {
        let top = rows()
            .filter_map(|i| (group_of(PLUGINS[i].name) == g).then(|| place(PLUGINS[i].name)).flatten())
            .min_by(|a, b| a[1].total_cmp(&b[1]).then(a[0].total_cmp(&b[0])));
        if let Some(b) = top {
            ui.text(group_title(g), [b[0] + 2.0, b[1] - 19.0, b[2], b[1] - 3.0], 11.0, 600, SOFT, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        }
    }
}

/// %ProgramData%\plugin-launcher\prefs.txt: which installed components the user turned off.
pub(crate) fn prefs_path() -> PathBuf {
    program_data().join("plugin-launcher").join("prefs.txt")
}

/// Installed and not turned off in the manager (1.3).
pub(crate) fn enabled(i: usize) -> bool {
    !INSTALLED[i].load(Relaxed) || prefs::is_enabled(&prefs_path(), PLUGINS[i].name)
}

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
