//! The system proxy (Settings > Network & Internet > Proxy) for curl.exe: curl does not read Windows' registry proxy,
//! and under SYSTEM (the hourly watcher) the settings live in the signed-in user's hive, not in SYSTEM's HKCU.

/// Parses `ProxyServer` from the Internet Settings key. It is either `host:port` for every protocol or a
/// per-protocol list like `http=host:port;https=host:port;socks=host:port`. `scheme` = "https" or "http".
/// A plain server applies to every scheme; an explicit `https=` entry falls back to the `http=` one.
pub fn pick_proxy(server: &str, scheme: &str) -> Option<String> {
    let clean = |s: &str| {
        let s = s.trim();
        (!s.is_empty() && !s.chars().any(|c| c.is_whitespace() || c.is_control()) && !s.starts_with('-')).then(|| s.to_string())
    };
    if !server.contains('=') {
        return (!server.contains(';')).then(|| clean(server)).flatten();
    }
    let mut http = None;
    let mut exact = None;
    for part in server.split(';') {
        let Some((proto, addr)) = part.split_once('=') else { continue };
        match proto.trim().to_ascii_lowercase().as_str() {
            "http" => http = clean(addr),
            p if p == scheme.to_ascii_lowercase() => exact = clean(addr),
            _ => {}
        }
    }
    exact.or(http)
}

/// The proxy curl should use, read from `hive` (`HKCU` or `HKU\<sid>`); None when it is off or unset.
pub fn proxy_for_hive(hive: &str) -> Option<String> {
    let key = format!(r"{hive}\Software\Microsoft\Windows\CurrentVersion\Internet Settings");
    if winforge_common::reg::get_dword(&key, "ProxyEnable").unwrap_or(0) == 0 {
        return None;
    }
    pick_proxy(&winforge_common::reg::get_text(&key, "ProxyServer")?, "https")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_proxy_for_the_protocol() {
        assert_eq!(pick_proxy("127.0.0.1:8080", "https").as_deref(), Some("127.0.0.1:8080"));
        assert_eq!(pick_proxy(" http=10.0.0.1:3128;https=10.0.0.2:8443;ftp=x ", "https").as_deref(), Some("10.0.0.2:8443"));
        assert_eq!(pick_proxy("http=10.0.0.1:3128;socks=10.0.0.9:1080", "https").as_deref(), Some("10.0.0.1:3128"), "https falls back to http");
        assert_eq!(pick_proxy("socks=10.0.0.9:1080", "https"), None, "a SOCKS-only list is not an HTTPS proxy");
        assert_eq!(pick_proxy("", "https"), None);
        assert_eq!(pick_proxy("   ", "https"), None);
        assert_eq!(pick_proxy("-o C:\\x", "https"), None, "a value that looks like a curl option is refused");
        assert_eq!(pick_proxy("host:80;extra", "https"), None, "a plain value with junk is not passed through");
    }

    #[test]
    fn reads_the_current_users_proxy_setting() {
        let hive = r"HKCU\Software\winforge-proxy-test-77a1";
        let k = format!(r"{hive}\Software\Microsoft\Windows\CurrentVersion\Internet Settings");
        let _ = proxy_for_hive(hive); // missing key: no proxy, no panic
        assert!(winforge_common::reg::set_dword(&k, "ProxyEnable", 1));
        assert!(winforge_common::reg::set_text(&k, "ProxyServer", "http=10.0.0.1:3128;https=10.0.0.2:8443"));
        assert_eq!(proxy_for_hive(hive).as_deref(), Some("10.0.0.2:8443"));
        assert!(winforge_common::reg::set_dword(&k, "ProxyEnable", 0));
        assert_eq!(proxy_for_hive(hive), None, "disabled proxy is ignored");
        assert!(winforge_common::reg::delete_key(hive));
    }
}
