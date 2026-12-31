//! The seven performance profiles (M7) and their saved settings.
//! A profile is a named list of boost actions (keys of rtaskmgr's boost `Id`: `game`, `calm`, ...). Built-in
//! profiles never switch on Defender exclusions or VBS/HVCI: those need the person's explicit choice, so they can
//! only appear in a Custom list the person saved themselves. Settings live in `%ProgramData%\WinForge\profiles.json`.
use crate::t;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProfileId {
    Default,
    Gaming,
    CompetitiveGaming,
    Work,
    Development,
    PowerSaving,
    Custom,
}

pub const ALL: [ProfileId; 7] = [
    ProfileId::Default,
    ProfileId::Gaming,
    ProfileId::CompetitiveGaming,
    ProfileId::Work,
    ProfileId::Development,
    ProfileId::PowerSaving,
    ProfileId::Custom,
];

/// Every boost action a profile may switch on, in display order.
pub const ACTIONS: [&str; 12] = ["game", "work", "memnow", "memauto", "calm", "shell", "updaters", "defender", "ntfs", "dns", "background", "vbs"];
/// Actions that weaken a Windows security feature and therefore are never part of a built-in profile.
pub const EXPLICIT_ONLY: [&str; 2] = ["defender", "vbs"];

impl ProfileId {
    pub fn key(self) -> &'static str {
        match self {
            ProfileId::Default => "default",
            ProfileId::Gaming => "gaming",
            ProfileId::CompetitiveGaming => "competitive_gaming",
            ProfileId::Work => "work",
            ProfileId::Development => "development",
            ProfileId::PowerSaving => "power_saving",
            ProfileId::Custom => "custom",
        }
    }

    pub fn from_key(k: &str) -> Option<ProfileId> {
        ALL.iter().copied().find(|p| p.key() == k)
    }

    /// A profile a trigger may switch to (not Default, not Custom).
    pub fn is_trigger_target(self) -> bool {
        !matches!(self, ProfileId::Default | ProfileId::Custom)
    }

    pub fn title(self) -> &'static str {
        match self {
            ProfileId::Default => t!("По умолчанию", "Default", ar: "افتراضي", ja: "既定", pt: "Padrão", zh: "默认", es: "Predeterminado", de: "Standard", fr: "Par défaut", tr: "Varsayılan", tw: "預設", uk: "За замовчуванням", pl: "Domyślny"),
            ProfileId::Gaming => t!("Игровой", "Gaming", ar: "الألعاب", ja: "ゲーム", pt: "Jogos", zh: "游戏", es: "Juegos", de: "Spiel", fr: "Jeu", tr: "Oyun", tw: "遊戲", uk: "Ігровий", pl: "Gra"),
            ProfileId::CompetitiveGaming => t!("Соревновательный", "Competitive gaming", ar: "الألعاب التنافسية", ja: "競技ゲーム", pt: "Jogos competitivos", zh: "竞技游戏", es: "Juegos competitivos", de: "Wettkampfspiele", fr: "Jeu compétitif", tr: "Rekabetçi oyun", tw: "競技遊戲", uk: "Змагальний", pl: "Gra rywalizacyjna"),
            ProfileId::Work => t!("Рабочий", "Work", ar: "العمل", ja: "作業", pt: "Trabalho", zh: "工作", es: "Trabajo", de: "Arbeit", fr: "Travail", tr: "İş", tw: "工作", uk: "Робочий", pl: "Praca"),
            ProfileId::Development => t!("Разработка", "Development", ar: "التطوير", ja: "開発", pt: "Desenvolvimento", zh: "开发", es: "Desarrollo", de: "Entwicklung", fr: "Développement", tr: "Geliştirme", tw: "開發", uk: "Розробка", pl: "Programowanie"),
            ProfileId::PowerSaving => t!("Экономия энергии", "Power saving", ar: "توفير الطاقة", ja: "省電力", pt: "Economia de energia", zh: "节能", es: "Ahorro de energía", de: "Energiesparen", fr: "Économie d’énergie", tr: "Güç tasarrufu", tw: "省電", uk: "Енергозбереження", pl: "Oszczędzanie energii"),
            ProfileId::Custom => t!("Свой", "Custom", ar: "مخصّص", ja: "カスタム", pt: "Personalizado", zh: "自定义", es: "Personalizado", de: "Benutzerdefiniert", fr: "Personnalisé", tr: "Özel", tw: "自訂", uk: "Власний", pl: "Niestandardowy"),
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            ProfileId::Default => t!("Без изменений: система как есть", "No changes: the system as it is", ar: "بلا تغييرات: النظام كما هو", ja: "変更なし: 現在のシステムのまま", pt: "Sem alterações: o sistema como está", zh: "不做更改：保持系统原样", es: "Sin cambios: el sistema tal cual", de: "Keine Änderungen: System wie es ist", fr: "Aucune modification : le système tel quel", tr: "Değişiklik yok: sistem olduğu gibi", tw: "不變更：系統保持原樣", uk: "Без змін: система як є", pl: "Bez zmian: system taki, jaki jest"),
            ProfileId::Gaming => t!("Игровой режим, тихий фон, автоочистка памяти", "Game Mode, quiet background, automatic memory purge", ar: "وضع الألعاب وخلفية هادئة وتنظيف تلقائي للذاكرة", ja: "ゲームモード、静かなバックグラウンド、メモリの自動整理", pt: "Modo jogo, fundo discreto, limpeza automática da memória", zh: "游戏模式、安静后台、自动清理内存", es: "Modo juego, fondo discreto, limpieza automática de memoria", de: "Spielmodus, ruhiger Hintergrund, automatische Speicherbereinigung", fr: "Mode jeu, arrière-plan discret, vidage auto de la mémoire", tr: "Oyun Modu, sessiz arka plan, otomatik bellek temizleme", tw: "遊戲模式、安靜背景、自動清理記憶體", uk: "Ігровий режим, тихий фон, автоочищення пам’яті", pl: "Tryb gry, cichy kontekst, automatyczne czyszczenie pamięci"),
            ProfileId::CompetitiveGaming => t!("Игровой режим, тихий фон, очистка памяти, Start и виджеты закрыты", "Game Mode, quiet background, memory purge, Start and Widgets blocked", ar: "وضع الألعاب وخلفية هادئة وتنظيف الذاكرة وإيقاف Start والودجات", ja: "ゲームモード、静かなバックグラウンド、メモリ整理、Start とウィジェットを停止", pt: "Modo jogo, fundo discreto, limpeza de memória, Start e widgets bloqueados", zh: "游戏模式、安静后台、清理内存、屏蔽开始菜单和小组件", es: "Modo juego, fondo discreto, limpieza de memoria, Inicio y widgets bloqueados", de: "Spielmodus, ruhiger Hintergrund, Speicherbereinigung, Start und Widgets blockiert", fr: "Mode jeu, arrière-plan discret, vidage mémoire, Start et widgets bloqués", tr: "Oyun Modu, sessiz arka plan, bellek temizleme, Başlat ve araçlar engelli", tw: "遊戲模式、安靜背景、清理記憶體、封鎖開始與小工具", uk: "Ігровий режим, тихий фон, очищення пам’яті, Start і віджети заблоковано", pl: "Tryb gry, cichy kontekst, czyszczenie pamięci, Start i widżety zablokowane"),
            ProfileId::Work => t!("Останавливает игровые службы и лаунчеры на время работы", "Stops game services and launchers for the work session", ar: "يوقف خدمات وأدوات تشغيل الألعاب أثناء العمل", ja: "作業中はゲームのサービスとランチャーを停止", pt: "Para serviços e lançadores de jogos durante o trabalho", zh: "工作期间停止游戏服务和启动器", es: "Detiene servicios y lanzadores de juegos durante el trabajo", de: "Stoppt Spiel-Dienste und Launcher während der Arbeit", fr: "Arrête les services et lanceurs de jeux pendant le travail", tr: "Çalışma sırasında oyun servislerini ve başlatıcıları durdurur", tw: "工作時停止遊戲服務與啟動器", uk: "Зупиняє ігрові служби та лаунчери на час роботи", pl: "Zatrzymuje usługi i launchery gier na czas pracy"),
            ProfileId::Development => t!("Рабочий профиль и один обновлятор winget для инструментов разработки", "Work session plus one winget updater for the dev tools", ar: "ملف العمل مع محدّث winget واحد لأدوات التطوير", ja: "作業向けに加え、開発ツール用の winget 一括アップデーター", pt: "Sessão de trabalho e um atualizador winget para as ferramentas", zh: "工作会话，并用一个 winget 更新器管理开发工具", es: "Sesión de trabajo y un actualizador winget para las herramientas", de: "Arbeitssitzung plus ein winget-Updater für die Entwicklungswerkzeuge", fr: "Session de travail et un updater winget pour les outils de dev", tr: "Çalışma oturumu ve geliştirme araçları için tek winget güncelleyici", tw: "工作工作階段，加上開發工具用的 winget 更新器", uk: "Робоча сесія та один оновлювач winget для інструментів розробки", pl: "Sesja pracy oraz jeden aktualizator winget dla narzędzi deweloperskich"),
            ProfileId::PowerSaving => t!("Тихий фон, очистка памяти и ограничение фоновых задач", "Quiet background, memory purge and background limits", ar: "خلفية هادئة وتنظيف الذاكرة وحدود للمهام الخلفية", ja: "静かなバックグラウンド、メモリ整理、バックグラウンド制限", pt: "Fundo discreto, limpeza de memória e limites de fundo", zh: "安静后台、清理内存和后台任务限制", es: "Fondo discreto, limpieza de memoria y límites en segundo plano", de: "Ruhiger Hintergrund, Speicherbereinigung und Hintergrundgrenzen", fr: "Arrière-plan discret, vidage mémoire et limites d’arrière-plan", tr: "Sessiz arka plan, bellek temizleme ve arka plan sınırları", tw: "安靜背景、清理記憶體與限制背景工作", uk: "Тихий фон, очищення пам’яті та обмеження фонових задач", pl: "Cichy kontekst, czyszczenie pamięci i limity zadań w tle"),
            ProfileId::Custom => t!("Ваш собственный список действий", "Your own list of actions", ar: "قائمتك الخاصة من الإجراءات", ja: "自分だけのアクション一覧", pt: "Sua própria lista de ações", zh: "你自己的操作列表", es: "Tu propia lista de acciones", de: "Deine eigene Liste von Aktionen", fr: "Votre propre liste d’actions", tr: "Kendi eylem listeniz", tw: "你自己的動作清單", uk: "Ваш власний список дій", pl: "Twoja własna lista działań"),
        }
    }
}

/// Known actions only, without duplicates, in `ACTIONS` order.
pub fn sanitize(actions: &[String]) -> Vec<String> {
    ACTIONS.iter().filter(|a| actions.iter().any(|x| x.eq_ignore_ascii_case(a))).map(|a| a.to_string()).collect()
}

/// The actions of a built-in profile (never includes `EXPLICIT_ONLY`).
pub fn builtin_actions(id: ProfileId) -> Vec<String> {
    let list: &[&str] = match id {
        ProfileId::Default | ProfileId::Custom => &[],
        ProfileId::Gaming => &["game", "calm", "memauto"],
        ProfileId::CompetitiveGaming => &["game", "calm", "memauto", "shell"],
        ProfileId::Work => &["work"],
        ProfileId::Development => &["work", "updaters"],
        ProfileId::PowerSaving => &["calm", "memauto", "background"],
    };
    list.iter().filter(|a| !EXPLICIT_ONLY.contains(a)).map(|a| a.to_string()).collect()
}

#[derive(Clone, PartialEq, Debug)]
pub struct Triggers {
    pub enabled: bool,
    pub game: ProfileId,
    pub battery: ProfileId,
}

impl Default for Triggers {
    fn default() -> Self {
        Triggers { enabled: false, game: ProfileId::Gaming, battery: ProfileId::PowerSaving }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    pub active: ProfileId,
    pub custom: Vec<String>,
    pub triggers: Triggers,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { active: ProfileId::Default, custom: Vec::new(), triggers: Triggers::default() }
    }
}

pub fn file() -> PathBuf {
    PathBuf::from(crate::launch::program_data_dir()).join(r"WinForge\profiles.json")
}

/// Actions a profile would switch on with these settings; Custom uses the saved list.
pub fn actions_of(s: &Settings, id: ProfileId) -> Vec<String> {
    if id == ProfileId::Custom { sanitize(&s.custom) } else { builtin_actions(id) }
}

pub fn encode(s: &Settings) -> String {
    let list = |v: &[String]| v.iter().map(|a| format!("\"{a}\"")).collect::<Vec<_>>().join(",");
    format!(
        "{{\"active\":\"{}\",\"custom\":[{}],\"triggers\":{{\"enabled\":{},\"game\":\"{}\",\"battery\":\"{}\"}}}}",
        s.active.key(),
        list(&s.custom),
        s.triggers.enabled,
        s.triggers.game.key(),
        s.triggers.battery.key()
    )
}

fn string_after(text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let rest = text[text.find(&needle)? + needle.len()..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    Some(rest[..rest.find('"')?].to_string())
}

/// Tolerant reader: anything missing or unknown falls back to the default; never fails.
pub fn decode(text: &str) -> Settings {
    let mut s = Settings::default();
    if let Some(a) = string_after(text, "active").and_then(|k| ProfileId::from_key(&k)) {
        s.active = a;
    }
    if let (Some(start), Some(end)) = (text.find("\"custom\""), text.find("\"triggers\"")) {
        let body = &text[start..end.max(start)];
        let items: Vec<String> = body.split('"').skip(1).step_by(2).skip(1).map(String::from).collect();
        s.custom = sanitize(&items);
    }
    s.triggers.enabled = text.contains("\"enabled\":true");
    if let Some(p) = string_after(text, "game").and_then(|k| ProfileId::from_key(&k)).filter(|p| p.is_trigger_target()) {
        s.triggers.game = p;
    }
    if let Some(p) = string_after(text, "battery").and_then(|k| ProfileId::from_key(&k)).filter(|p| p.is_trigger_target()) {
        s.triggers.battery = p;
    }
    s
}

pub fn load_in(path: &Path) -> Settings {
    std::fs::read_to_string(path).map(|t| decode(&t)).unwrap_or_default()
}

pub fn load() -> Settings {
    load_in(&file())
}

/// Writes through a temporary file and a rename, so a crash never leaves half a JSON behind.
pub fn save_in(path: &Path, s: &Settings) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, encode(s))?;
    std::fs::rename(&tmp, path)
}

pub fn save(s: &Settings) -> std::io::Result<()> {
    save_in(&file(), s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_round_trip() {
        for p in ALL {
            assert_eq!(ProfileId::from_key(p.key()), Some(p));
            assert!(!p.title().is_empty() && !p.desc().is_empty());
        }
        assert_eq!(ProfileId::from_key("x"), None);
    }

    #[test]
    fn builtin_profiles_never_enable_defender_or_vbs() {
        for p in ALL {
            for a in builtin_actions(p) {
                assert!(ACTIONS.contains(&a.as_str()));
                assert!(!EXPLICIT_ONLY.contains(&a.as_str()), "{} enables {a}", p.key());
            }
        }
        assert!(builtin_actions(ProfileId::Default).is_empty());
        assert!(builtin_actions(ProfileId::Gaming).contains(&"game".to_string()));
    }

    #[test]
    fn sanitize_keeps_known_keys_in_order() {
        let got = sanitize(&["vbs".into(), "calm".into(), "nope".into(), "GAME".into(), "calm".into()]);
        assert_eq!(got, vec!["game", "calm", "vbs"]);
    }

    #[test]
    fn settings_round_trip() {
        let s = Settings {
            active: ProfileId::Gaming,
            custom: vec!["calm".into(), "calm".into(), "bogus".into(), "ntfs".into()],
            triggers: Triggers { enabled: true, game: ProfileId::CompetitiveGaming, battery: ProfileId::PowerSaving },
        };
        let back = decode(&encode(&s));
        assert_eq!(back.active, ProfileId::Gaming);
        assert_eq!(back.custom, vec!["calm", "ntfs"]);
        assert_eq!(back.triggers, s.triggers);
    }

    #[test]
    fn bad_text_falls_back_to_defaults() {
        for t in ["", "garbage", "{}", "{\"active\":\"nope\",\"triggers\":{\"enabled\":true,\"game\":\"default\",\"battery\":\"custom\"}}"] {
            let s = decode(t);
            assert_eq!(s.active, ProfileId::Default);
            assert!(s.triggers.game.is_trigger_target() && s.triggers.battery.is_trigger_target());
        }
        assert!(!decode("{\"triggers\":{\"enabled\":false}}").triggers.enabled);
        assert!(!decode("").triggers.enabled);
    }

    #[test]
    fn save_and_load_file() {
        let d = std::env::temp_dir().join(format!("winforge-profiles-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let p = d.join("profiles.json");
        let mut s = Settings::default();
        s.active = ProfileId::Development;
        s.custom = vec!["dns".into()];
        save_in(&p, &s).unwrap();
        assert_eq!(load_in(&p), s);
        assert_eq!(actions_of(&s, ProfileId::Custom), vec!["dns"]);
        assert_eq!(load_in(&d.join("missing.json")), Settings::default());
        let _ = std::fs::remove_dir_all(&d);
    }
}
