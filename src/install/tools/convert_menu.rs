//! Explorer right-click menu for MediaForge ("WinForge ile Dönüştür"): pure registry text, imported by `apps.rs`.
//! One verb per conversion; Explorer runs `"mediaforge.exe" convert "%1" --to <fmt> --alert` once per selected file.

/// Registry key of the cascading menu under `*` (all files). Our own name; removed on uninstall.
pub(crate) const CONVERT_MENU_KEY: &str = r"HKLM\SOFTWARE\Classes\*\shell\WinForgeConvert";

/// (subkey, label, mediaforge format id). The numeric prefix fixes the order inside the submenu.
pub(crate) const CONVERT_VERBS: [(&str, &str, &str); 7] = [
    ("01webp", "WebP'ye dönüştür", "webp"),
    ("02png", "PNG'ye dönüştür", "png"),
    ("03jpg", "JPG'ye dönüştür", "jpg"),
    ("04h264", "MP4 (H.264) olarak dönüştür", "mp4"),
    ("05h265", "MP4 (H.265 / HEVC) olarak dönüştür", "hevc"),
    ("06mp3", "MP3'e dönüştür", "mp3"),
    ("07wav", "WAV'a dönüştür", "wav"),
];

/// The .reg text (write it as UTF-16LE through `reg_utf16`). Backslashes and quotes are escaped for `reg import`.
pub(crate) fn convert_menu_reg(exe: &str) -> String {
    let exe = exe.replace('\\', r"\\");
    let mut r = format!(
        "Windows Registry Editor Version 5.00\r\n\r\n[HKEY_LOCAL_MACHINE\\SOFTWARE\\Classes\\*\\shell\\WinForgeConvert]\r\n\"MUIVerb\"=\"WinForge ile Dönüştür\"\r\n\"SubCommands\"=\"\"\r\n\"Icon\"=\"\\\"{exe}\\\",0\"\r\n"
    );
    for (key, label, fmt) in CONVERT_VERBS {
        r += &format!(
            "\r\n[HKEY_LOCAL_MACHINE\\SOFTWARE\\Classes\\*\\shell\\WinForgeConvert\\shell\\{key}]\r\n@=\"{label}\"\r\n\r\n[HKEY_LOCAL_MACHINE\\SOFTWARE\\Classes\\*\\shell\\WinForgeConvert\\shell\\{key}\\command]\r\n@=\"\\\"{exe}\\\" convert \\\"%1\\\" --to {fmt} --alert\"\r\n"
        );
    }
    r
}

/// `reg import` reads ANSI or UTF-16LE with a BOM; the labels carry Turkish letters, so write UTF-16LE.
pub(crate) fn reg_utf16(text: &str) -> Vec<u8> {
    let mut out = vec![0xFF, 0xFE];
    for u in text.encode_utf16() {
        out.extend_from_slice(&u.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_has_every_verb() {
        let reg = convert_menu_reg(r"C:\Program Files\mediaforge\mediaforge.exe");
        assert!(CONVERT_MENU_KEY.ends_with(r"\WinForgeConvert"), "key changed: update apps.rs too");
        assert!(reg.starts_with("Windows Registry Editor Version 5.00\r\n"));
        assert!(reg.contains(r"[HKEY_LOCAL_MACHINE\SOFTWARE\Classes\*\shell\WinForgeConvert]"));
        assert!(reg.contains(r#""MUIVerb"="WinForge ile Dönüştür""#));
        assert!(reg.contains(r#""Icon"="\"C:\\Program Files\\mediaforge\\mediaforge.exe\",0""#));
        for (key, label, fmt) in CONVERT_VERBS {
            assert!(reg.contains(&format!("shell\\{key}]")), "missing key {key}");
            assert!(reg.contains(&format!("@=\"{label}\"")), "missing label {label}");
            assert!(reg.contains(&format!("--to {fmt} --alert")), "missing format {fmt}");
        }
        assert_eq!(reg.matches("\\command]").count(), 7);
        assert_eq!(reg.matches("convert \\\"%1\\\"").count(), 7);
    }

    #[test]
    fn reg_file_is_utf16le_with_bom() {
        let b = reg_utf16("@=\"ş\"");
        assert_eq!(&b[..2], &[0xFF, 0xFE]);
        assert_eq!(b.len() % 2, 0);
        let units: Vec<u16> = b[2..].chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        assert_eq!(String::from_utf16(&units).unwrap(), "@=\"ş\"");
    }
}
