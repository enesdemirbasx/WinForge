// The allowlist of DNS-blocked domains: a domain the person keeps reachable is left out of the hosts block,
// and the block is rewritten in place (the rest of the hosts file is kept as it was).
use crate::catalog::{BLOCK, HOSTS_BEGIN};
use crate::probe::{
    dns_allow_path, flush_dns, hosts_block_for, hosts_path, read_allowlist, read_hosts, strip_block,
    write_allowlist, write_hosts,
};
use std::io;
use winforge_common::tf;

fn normalize(s: &str) -> String {
    s.trim().trim_end_matches('.').to_lowercase()
}

/// The allowlist after adding or removing one domain; an unknown or non-blocked domain is refused.
pub(crate) fn edited(list: &[String], domain: &str, add: bool) -> Result<Vec<String>, String> {
    let domain = normalize(domain);
    if domain.is_empty() || !BLOCK.iter().any(|d| d.eq_ignore_ascii_case(&domain)) {
        return Err(tf!(
            "'{domain}' нет в списке блокировки",
            "'{domain}' is not in the block list",
            ar: "'{domain}' ليس في قائمة الحظر",
            ja: "'{domain}' はブロック リストにありません",
            pt: "'{domain}' não está na lista de bloqueio",
            zh: "'{domain}' 不在阻止列表中",
            es: "'{domain}' no está en la lista de bloqueo",
            de: "'{domain}' steht nicht auf der Sperrliste",
            fr: "'{domain}' ne figure pas dans la liste de blocage",
            tr: "'{domain}' engelleme listesinde değil",
            tw: "'{domain}' 不在封鎖清單中",
            uk: "'{domain}' немає в списку блокування",
            pl: "'{domain}' nie ma na liście blokowania"
        ));
    }
    let mut out: Vec<String> = list
        .iter()
        .map(|d| normalize(d))
        .filter(|d| !d.is_empty() && *d != domain)
        .collect();
    if add {
        out.push(domain);
    }
    out.sort();
    out.dedup();
    Ok(out)
}

/// The hosts text with our block replaced by `block`; everything outside the block stays byte for byte.
pub(crate) fn merge_hosts(text: &str, block: &str) -> String {
    let base = strip_block(text);
    let combined = if base.trim().is_empty() {
        block.to_string()
    } else {
        format!("{}\r\n\r\n{block}", base.trim_end_matches(['\r', '\n']))
    };
    combined.trim_start_matches(['\r', '\n']).to_string()
}

/// Rewrites the block from the allowlist when the hosts file already has one. No block, nothing to sync.
pub(crate) fn sync_hosts() -> Result<(), String> {
    let path = hosts_path();
    let text = match read_hosts(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    if !text.contains(HOSTS_BEGIN) {
        return Ok(());
    }
    let new = merge_hosts(&text, &hosts_block_for(&read_allowlist(&dns_allow_path())));
    if new == text {
        return Ok(());
    }
    write_hosts(&path, &new).map_err(|e| format!("{}: {e}", path.display()))?;
    flush_dns();
    Ok(())
}

/// `--allow` / `--unallow`: keep one domain reachable (or blocked again) and update the hosts block if present.
pub(crate) fn set_allowed(domain: &str, add: bool) -> Result<(), String> {
    let path = dns_allow_path();
    let list = edited(&read_allowlist(&path), domain, add)?;
    write_allowlist(&path, &list).map_err(|e| {
        tf!(
            "Не удалось записать {}: {e}",
            "Could not write {}: {e}",
            ar: "تعذر كتابة {}: {e}",
            ja: "{} を書き込めませんでした: {e}",
            pt: "Não foi possível gravar {}: {e}",
            zh: "无法写入 {}：{e}",
            es: "No se pudo escribir {}: {e}",
            de: "{} konnte nicht geschrieben werden: {e}",
            fr: "Impossible d’écrire {} : {e}",
            tr: "{} yazılamadı: {e}",
            tw: "無法寫入 {}：{e}",
            uk: "Не вдалося записати {}: {e}",
            pl: "Nie można zapisać {}: {e}",
            path.display()
        )
    })?;
    sync_hosts()?;
    let d = normalize(domain);
    if add {
        println!("{}", tf!("Домен {d} снова доступен (исключён из блокировки hosts)", "Domain {d} is reachable again (left out of the hosts block)", ar: "أصبح النطاق {d} متاحًا مجددًا (مستثنى من حظر hosts)", ja: "ドメイン {d} に再びアクセスできます (hosts のブロックから除外)", pt: "O domínio {d} está acessível novamente (fora do bloqueio do hosts)", zh: "域名 {d} 已恢复访问（已从 hosts 阻止中排除）", es: "El dominio {d} vuelve a ser accesible (fuera del bloqueo de hosts)", de: "Die Domain {d} ist wieder erreichbar (vom hosts-Block ausgenommen)", fr: "Le domaine {d} est de nouveau joignable (hors du blocage hosts)", tr: "{d} alan adı yeniden erişilebilir (hosts engellemesinden çıkarıldı)", tw: "網域 {d} 已恢復可連線（已從 hosts 封鎖中排除）", uk: "Домен {d} знову доступний (виключено з блокування hosts)", pl: "Domena {d} jest znów dostępna (poza blokadą hosts)"));
    } else {
        println!("{}", tf!("Домен {d} снова заблокирован", "Domain {d} is blocked again", ar: "تم حظر النطاق {d} مرة أخرى", ja: "ドメイン {d} は再びブロックされました", pt: "O domínio {d} está bloqueado novamente", zh: "域名 {d} 已再次阻止", es: "El dominio {d} vuelve a estar bloqueado", de: "Die Domain {d} ist wieder gesperrt", fr: "Le domaine {d} est de nouveau bloqué", tr: "{d} alan adı yeniden engellendi", tw: "網域 {d} 已再次封鎖", uk: "Домен {d} знову заблоковано", pl: "Domena {d} jest ponownie zablokowana"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edited_adds_removes_and_normalizes() {
        assert_eq!(edited(&[], "DOUBLECLICK.NET.", true).unwrap(), vec!["doubleclick.net"]);
        assert_eq!(edited(&["doubleclick.net".into()], "doubleclick.net", true).unwrap(), vec!["doubleclick.net"]);
        assert_eq!(edited(&[" b ".into(), "a".into()], "adnxs.com", true).unwrap(), vec!["a", "adnxs.com", "b"]);
        assert_eq!(edited(&["doubleclick.net".into(), "adnxs.com".into()], "DoubleClick.Net", false).unwrap(), vec!["adnxs.com"]);
        for bad in ["", "  ", "example.com", "not-in-list.test"] {
            assert!(edited(&[], bad, true).is_err(), "{bad}");
        }
    }

    #[test]
    fn merge_hosts_replaces_and_strips() {
        let orig = "# Copyright\r\n127.0.0.1 localhost\r\n";
        let wrap = |body: &str| format!("{HOSTS_BEGIN}\r\n{body}{}", crate::catalog::HOSTS_END);
        let block = wrap("0.0.0.0 a.test\r\n0.0.0.0 b.test\r\n") + "\r\n";
        let first = merge_hosts(orig, &block);
        assert_eq!(first, format!("{orig}\r\n{block}"));
        let next = wrap("0.0.0.0 a.test\r\n") + "\r\n";
        assert_eq!(merge_hosts(&first, &next), format!("{orig}\r\n{next}"));
        assert_eq!(merge_hosts("", &block), block);
        assert!(!merge_hosts(&merge_hosts(orig, &block), &next).contains("b.test"));
    }
}
