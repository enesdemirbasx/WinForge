use crate::{launch, style};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicU8, AtomicU64, Ordering::Relaxed},
};

/// The UI languages. The Windows display language by default (English if untranslated); the choice lives in %ProgramData%\WinForge\lang.txt.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Ru,
    Ja,
    Pt,
    Zh,
    /// Czech: texts without `cs:` show the English one (#259).
    Cs,
    Es,
    De,
    Fr,
    Tr,
    ZhTw,
    Ko,
    Uk,
    /// Arabic: texts without `ar:` show the English one. Windows controls of a window in this
    /// language are mirrored by `rtl::apply` (WS_EX_LAYOUTRTL); own-painted layouts stay as drawn.
    Ar,
    /// Polish: texts without `pl:` show the English one.
    Pl,
}

impl Lang {
    /// The name of the language in itself (for the switch button).
    pub fn name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Ru => "Русский",
            Lang::Ja => "日本語",
            Lang::Pt => "Português",
            Lang::Zh => "简体中文",
            Lang::Cs => "Čeština",
            Lang::ZhTw => "繁體中文（台灣）",
            Lang::Tr => "Türkçe",
            Lang::Fr => "Français",
            Lang::De => "Deutsch",
            Lang::Es => "Español",
            Lang::Ko => "한국어",
            Lang::Uk => "Українська",
            Lang::Ar => "العربية",
            Lang::Pl => "Polski",
        }
    }
    /// The languages the pickers offer: those with a complete translation (Russian is the source text,
    /// English the fallback). The other languages show English for most texts and are not offered.
    pub const OFFERED: [Lang; 3] = [Lang::En, Lang::Ru, Lang::Tr];
    /// True when the language is offered in the pickers (a complete translation).
    pub fn is_offered(self) -> bool {
        Self::OFFERED.contains(&self)
    }
    /// Right-to-left script (Arabic).
    pub fn is_rtl(self) -> bool {
        self == Lang::Ar
    }
    /// The language after this one: the switch button goes round them.
    pub fn next(self) -> Lang {
        match self {
            Lang::En => Lang::Ru,
            Lang::Ru => Lang::Ja,
            Lang::Ja => Lang::Pt,
            Lang::Pt => Lang::Zh,
            Lang::Zh => Lang::Cs,
            Lang::Cs => Lang::Es,
            Lang::Es => Lang::De,
            Lang::De => Lang::Fr,
            Lang::Fr => Lang::Tr,
            Lang::Tr => Lang::ZhTw,
            Lang::ZhTw => Lang::Ko,
            Lang::Ko => Lang::Uk,
            Lang::Uk => Lang::Ar,
            Lang::Ar => Lang::Pl,
            Lang::Pl => Lang::En,
        }
    }
    fn code(self) -> &'static str {
        ["en", "ru", "ja", "pt", "zh", "cs", "es", "de", "fr", "tr", "zh-TW", "ko", "uk", "ar", "pl"][self as usize]
    }
    /// The language of a code or a lang.txt line (`en`, `ru`, `ja`, `pt`, `zh`, `uk`, `ar`; `zh-CN`, `zh_CN`, `ar-SA`, and `ar_SA` work too).
    pub fn parse(s: &str) -> Lang {
        let s = s.strip_prefix('\u{feff}').unwrap_or(s).trim().to_ascii_lowercase().replace('_', "-");
        if ["zh-tw", "zh-hk", "zh-mo", "zh-hant"].iter().any(|p| s.starts_with(p)) {
            return Lang::ZhTw;
        }
        match s.get(..2) {
            Some("ru") => Lang::Ru,
            Some("ja") => Lang::Ja,
            Some("pt") => Lang::Pt,
            Some("zh") => Lang::Zh,
            Some("cs") => Lang::Cs,
            Some("tr") => Lang::Tr,
            Some("fr") => Lang::Fr,
            Some("de") => Lang::De,
            Some("es") => Lang::Es,
            Some("ko") => Lang::Ko,
            Some("uk") => Lang::Uk,
            Some("ar") => Lang::Ar,
            Some("pl") => Lang::Pl,
            _ => Lang::En,
        }
    }
}

static LANG: AtomicU8 = AtomicU8::new(u8::MAX); // MAX = not read yet, else a `Lang`
static LANG_AT: AtomicU64 = AtomicU64::new(0); // when lang.txt was last read, ms since 1970

pub(crate) fn file() -> Option<PathBuf> {
    // Debug builds and tests can isolate the file under WINFORGE_TEST_ROOT; release builds always use Windows' ProgramData.
    if cfg!(debug_assertions) {
        if let Some(root) = std::env::var_os("WINFORGE_TEST_ROOT") {
            return Some(PathBuf::from(root).join("WinForge").join("lang.txt"));
        }
    }
    Some(PathBuf::from(launch::program_data_dir()).join("WinForge").join("lang.txt"))
}

/// The current language at run time. In code that has unit tests use `lang!()` instead: it is always Russian under `cargo test`.
pub fn lang() -> Lang {
    if now_ms().saturating_sub(LANG_AT.load(Relaxed)) > 1000 {
        reload_lang(); // another WinForge program may have switched it
    }
    match LANG.load(Relaxed) {
        0 => Lang::En,
        1 => Lang::Ru,
        2 => Lang::Ja,
        3 => Lang::Pt,
        4 => Lang::Zh,
        5 => Lang::Cs,
        6 => Lang::Es,
        7 => Lang::De,
        8 => Lang::Fr,
        9 => Lang::Tr,
        10 => Lang::ZhTw,
        11 => Lang::Ko,
        12 => Lang::Uk,
        13 => Lang::Ar,
        14 => Lang::Pl,
        _ => {
            let l = file().and_then(|f| std::fs::read_to_string(f).ok()).map_or_else(system_lang, |s| Lang::parse(&s));
            LANG.store(l as u8, Relaxed);
            LANG_AT.store(now_ms(), Relaxed);
            l
        }
    }
}

/// Until a language is picked (no lang.txt yet, e.g. the installer's first start): the Windows display language
/// when it is one of `Lang::OFFERED` (a complete translation), English otherwise (#172).
fn system_lang() -> Lang {
    let l = lang_of_langid(unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() });
    if l.is_offered() { l } else { Lang::En }
}

/// The language of a Windows LANGID, by its primary language (the low 10 bits).
fn lang_of_langid(id: u16) -> Lang {
    match id & 0x3FF {
        0x19 => Lang::Ru,
        0x11 => Lang::Ja,
        0x16 => Lang::Pt,
        0x04 if matches!(id >> 10, 1 | 3 | 5) => Lang::ZhTw, // Taiwan, Hong Kong, Macau
        0x04 => Lang::Zh,
        0x05 => Lang::Cs,
        0x1F => Lang::Tr,
        0x0C => Lang::Fr,
        0x07 => Lang::De,
        0x0A => Lang::Es,
        0x12 => Lang::Ko,
        0x22 => Lang::Uk,
        0x01 => Lang::Ar,
        0x15 => Lang::Pl,
        _ => Lang::En,
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// Forgets the cached language: the next `lang()` reads lang.txt (on the broadcast, see `style::reload`).
pub fn reload_lang() {
    LANG.store(u8::MAX, Relaxed);
}

/// Switches this process, writes the choice and tells every WinForge window to repaint in it.
/// False: the file could not be written (an unelevated installer, a user without rights on %ProgramData%), so the
/// other programs keep their language; the caller can say so instead of promising a restart that changes nothing.
pub fn set_lang(l: Lang) -> bool {
    LANG.store(l as u8, Relaxed);
    LANG_AT.store(now_ms(), Relaxed);
    let ok = match file() {
        Some(f) => {
            let _ = std::fs::create_dir_all(f.parent().unwrap());
            std::fs::write(&f, l.code()).is_ok()
        }
        None => false,
    };
    if ok {
        unsafe { windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(windows_sys::Win32::UI::WindowsAndMessaging::HWND_BROADCAST, style::msg(), 0, 0) };
    }
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_file_accepts_utf8_bom_without_losing_chinese() {
        assert_eq!(Lang::parse(std::str::from_utf8(b"\xef\xbb\xbfzh").unwrap()), Lang::Zh);
        assert_eq!(Lang::parse(std::str::from_utf8(b"\xef\xbb\xbfzh-TW\r\n").unwrap()), Lang::ZhTw);
        assert_eq!(Lang::parse(" zh_CN\r\n"), Lang::Zh);
        assert_eq!(Lang::parse("zh-Hant"), Lang::ZhTw);
    }

    #[test]
    fn langid_maps_to_ui_language() {
        assert_eq!(lang_of_langid(0x0419), Lang::Ru); // ru-RU
        assert_eq!(lang_of_langid(0x0411), Lang::Ja);
        assert_eq!(lang_of_langid(0x0416), Lang::Pt); // pt-BR
        assert_eq!(lang_of_langid(0x0816), Lang::Pt); // pt-PT
        assert_eq!(lang_of_langid(0x0804), Lang::Zh); // zh-CN
        assert_eq!(lang_of_langid(0x0409), Lang::En);
        assert_eq!(lang_of_langid(0x0405), Lang::Cs); // cs-CZ
        assert_eq!(lang_of_langid(0x0C0A), Lang::Es); // es-ES
        assert_eq!(lang_of_langid(0x0407), Lang::De); // de-DE
        assert_eq!(lang_of_langid(0x040C), Lang::Fr); // fr-FR
        assert_eq!(lang_of_langid(0x041F), Lang::Tr); // tr-TR
        assert_eq!(lang_of_langid(0x0404), Lang::ZhTw); // zh-TW
        assert_eq!(lang_of_langid(0x0C04), Lang::ZhTw); // zh-HK
        assert_eq!(lang_of_langid(0x0412), Lang::Ko); // ko-KR
        assert_eq!(lang_of_langid(0x0422), Lang::Uk); // uk-UA
        assert_eq!(lang_of_langid(0x0401), Lang::Ar); // ar-SA
        assert_eq!(lang_of_langid(0x0415), Lang::Pl); // pl-PL
    }

    #[test]
    fn pickers_offer_only_complete_translations() {
        assert_eq!(Lang::OFFERED, [Lang::En, Lang::Ru, Lang::Tr]);
        assert!(Lang::En.is_offered() && Lang::Ru.is_offered() && Lang::Tr.is_offered());
        for l in [Lang::Cs, Lang::Ko, Lang::Ja, Lang::De, Lang::Ar, Lang::Pl, Lang::Uk, Lang::Zh, Lang::ZhTw, Lang::Fr, Lang::Es, Lang::Pt] {
            assert!(!l.is_offered(), "{l:?} has a partial translation and must not be offered");
        }
        // a Windows language without a complete translation falls back to English, not to a half-English UI
        assert!(!lang_of_langid(0x0411).is_offered()); // ja-JP: partial translation
        assert!(lang_of_langid(0x041F).is_offered()); // tr-TR: complete translation
    }

    #[test]
    fn polish_round_trips_and_rtl_flag() {
        assert_eq!(Lang::parse("pl"), Lang::Pl);
        assert_eq!(Lang::parse("pl-PL"), Lang::Pl);
        assert_eq!(Lang::Pl.name(), "Polski");
        assert!(Lang::Ar.is_rtl());
        assert!(!Lang::Pl.is_rtl());
        assert!(!Lang::En.is_rtl());
    }
}
