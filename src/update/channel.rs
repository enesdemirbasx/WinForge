//! Update channel (stable / developer, M4): the choice lives in HKLM next to the other update switches, and the
//! developer channel takes the newest prerelease tag from GitHub's releases API.
use super::*;

/// GitHub's releases list, newest first (public, unauthenticated; low rate limit, so only asked on the developer channel).
const RELEASES_API: &str = "https://api.github.com/repos/enesdemirbasx/WinForge/releases?per_page=30";

/// `"developer"` when the user chose the developer channel, else `"stable"`.
pub(crate) fn update_channel() -> &'static str {
    if winforge_common::reg::get_text(ARP, "AutoUpdateChannel").as_deref() == Some("developer") { "developer" } else { "stable" }
}

/// Stores the channel so the watcher and every later check follow it.
pub(crate) fn set_update_channel(developer: bool) -> Result<String, String> {
    run("reg", &["add", ARP, "/v", "AutoUpdateChannel", "/t", "REG_SZ", "/d", if developer { "developer" } else { "stable" }, "/f"])?;
    Ok(if developer {
        t!("канал разработчика включён", "developer update channel enabled", ar: "تم تفعيل قناة المطور", ja: "開発者チャネルを有効にしました", pt: "canal de desenvolvedor ativado", zh: "已启用开发者更新通道", es: "canal de desarrollador activado", de: "Entwickler-Kanal aktiviert", fr: "canal développeur activé", tr: "geliştirici kanalı etkin", tw: "已啟用開發人員更新通道", uk: "канал розробника увімкнено", pl: "kanał deweloperski włączony").to_string()
    } else {
        t!("стабильный канал обновлений", "stable update channel", ar: "قناة التحديث المستقرة", ja: "安定版チャネル", pt: "canal estável de atualizações", zh: "稳定更新通道", es: "canal estable de actualizaciones", de: "Stabiler Update-Kanal", fr: "canal stable", tr: "kararlı güncelleme kanalı", tw: "穩定版更新通道", uk: "стабільний канал оновлень", pl: "stabilny kanał aktualizacji").to_string()
    })
}

/// Reads a JSON string value starting at the opening quote; returns the text and what follows the closing quote.
fn json_string(s: &str) -> Option<(String, &str)> {
    let mut chars = s.strip_prefix('"')?.char_indices();
    let mut out = String::new();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some((out, &s[i + 2..])),
            '\\' => match chars.next()?.1 {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).map(|(_, c)| c).collect();
                    out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?).unwrap_or('?'));
                }
                other => out.push(other),
            },
            c => out.push(c),
        }
    }
    None
}

/// Whether a JSON object window has `"key": true` (spaces allowed around the colon).
fn field_true(window: &str, key: &str) -> bool {
    let needle = format!("\"{key}\"");
    let mut rest = window;
    while let Some(i) = rest.find(&needle) {
        rest = rest[i + needle.len()..].trim_start();
        if let Some(after) = rest.strip_prefix(':') {
            let after = after.trim_start();
            if let Some(after) = after.strip_prefix("true") {
                let next = after.trim_start().chars().next();
                if matches!(next, None | Some(',') | Some('}')) {
                    return true;
                }
            }
        }
    }
    false
}

/// The newest published, non-draft prerelease tag with a valid version from GitHub's `releases` JSON.
/// GitHub lists the fields of each release object with `tag_name` before `draft` and `prerelease`.
pub(crate) fn parse_dev_tag(json: &str) -> Option<String> {
    let mut rest = json;
    while let Some(i) = rest.find("\"tag_name\"") {
        rest = &rest[i + 10..];
        let after_key = rest.trim_start().strip_prefix(':')?.trim_start();
        let (tag, after) = json_string(after_key)?;
        let end = after.find("\"tag_name\"").unwrap_or(after.len());
        let object = &after[..end];
        if field_true(object, "prerelease") && !field_true(object, "draft") && winforge_common::install::parse_ver(&tag).is_some() {
            return Some(tag);
        }
        rest = &after[end..];
    }
    None
}

/// Asks GitHub for the newest developer tag; `None` when there is none yet (the stable release is used then).
pub(super) fn developer_tag(work: &Path, transport: &impl ReleaseTransport) -> Result<Option<String>, String> {
    let dst = work.join("releases.json");
    transport.fetch(RELEASES_API, &dst)?;
    let text = fs::read_to_string(&dst).map_err(|e| e.to_string())?;
    Ok(parse_dev_tag(&text))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"[
      {"tag_name":"v0.9.1","name":"0.9.1","draft":false,"prerelease":false},
      {"tag_name":"v0.9.2-rc.1","name":"rc","draft":false,"prerelease":false},
      {"tag_name":"v0.9.3-dev.2","name":"dev","draft": false, "prerelease" : true},
      {"tag_name":"v0.9.4-dev.1","name":"dev","draft":false,"prerelease":true}
    ]"#;

    #[test]
    fn finds_the_newest_stable_or_developer_tag() {
        assert_eq!(parse_dev_tag(SAMPLE).as_deref(), Some("v0.9.3-dev.2"));
        assert_eq!(parse_dev_tag(r#"[{"tag_name":"v1.0.0","prerelease":false}]"#), None);
        assert_eq!(parse_dev_tag(r#"[{"tag_name":"v1.0.0","draft":true,"prerelease":true}]"#), None);
        assert_eq!(parse_dev_tag(r#"[{"tag_name":"nightly","prerelease":true}]"#), None);
        assert_eq!(parse_dev_tag("not json"), None);
    }

    #[test]
    fn json_strings_and_flags() {
        assert_eq!(json_string(r#""a\"b" tail"#), Some(("a\"b".into(), " tail")));
        assert!(field_true(r#""prerelease":true,"x":1"#, "prerelease"));
        assert!(!field_true(r#""prerelease":false"#, "prerelease"));
        assert!(!field_true(r#""prerelease":trueish"#, "prerelease"));
    }
}
