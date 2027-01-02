//! Markup helpers: HTML escaping, a small Markdown-to-HTML writer and an HTML-to-text reader.

pub fn html_escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            c => o.push(c),
        }
    }
    o
}

pub fn html_unescape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        o.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(end) = rest.find(';').filter(|&e| e <= 10) else {
            o.push('&');
            rest = &rest[1..];
            continue;
        };
        let ent = &rest[1..end];
        let ch = match ent {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" | "#39" => Some('\''),
            "nbsp" => Some(' '),
            "copy" => Some('\u{a9}'),
            "hellip" => Some('\u{2026}'),
            "mdash" => Some('\u{2014}'),
            "ndash" => Some('\u{2013}'),
            _ => ent
                .strip_prefix("#x")
                .or_else(|| ent.strip_prefix("#X"))
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| ent.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match ch {
            Some(c) => o.push(c),
            None => o.push_str(&rest[..=end]),
        }
        rest = &rest[end + 1..];
    }
    o.push_str(rest);
    o
}

/// Inline Markdown (bold, italic, code, links) to HTML. Only http(s)/relative links survive.
fn md_inline(s: &str) -> String {
    let b: Vec<char> = s.chars().collect();
    let mut o = String::new();
    let mut i = 0;
    while i < b.len() {
        let rest: String = b[i..].iter().collect();
        if b[i] == '`'
            && let Some(end) = rest[1..].find('`')
        {
            o.push_str(&format!("<code>{}</code>", html_escape(&rest[1..1 + end])));
            i += end + 2;
            continue;
        }
        if rest.starts_with("**")
            && let Some(end) = rest[2..].find("**")
        {
            o.push_str(&format!("<strong>{}</strong>", md_inline(&rest[2..2 + end])));
            i += end + 4;
            continue;
        }
        if (b[i] == '*' || b[i] == '_')
            && let Some(end) = rest[1..].find(b[i])
            && end > 0
        {
            o.push_str(&format!("<em>{}</em>", md_inline(&rest[1..1 + end])));
            i += end + 2;
            continue;
        }
        if b[i] == '['
            && let Some(close) = rest.find("](")
            && let Some(end) = rest[close + 2..].find(')')
        {
            let url = &rest[close + 2..close + 2 + end];
            if !url.contains('"') && !url.to_ascii_lowercase().starts_with("javascript:") {
                o.push_str(&format!("<a href=\"{}\">{}</a>", html_escape(url), md_inline(&rest[1..close])));
                i += close + 3 + end;
                continue;
            }
        }
        let mut buf = [0u8; 4];
        o.push_str(&html_escape(b[i].encode_utf8(&mut buf)));
        i += 1;
    }
    o
}

pub fn md_to_html(md: &str) -> String {
    let mut out = String::new();
    let mut in_list = false;
    let close_list = |out: &mut String, in_list: &mut bool| {
        if *in_list {
            out.push_str("</ul>\n");
            *in_list = false;
        }
    };
    for line in md.lines() {
        let t = line.trim_end();
        let heading = t.chars().take_while(|&c| c == '#').count();
        if heading > 0 && heading <= 6 && t[heading..].starts_with(' ') {
            close_list(&mut out, &mut in_list);
            out.push_str(&format!("<h{heading}>{}</h{heading}>\n", md_inline(t[heading + 1..].trim())));
        } else if t.starts_with("- ") || t.starts_with("* ") {
            if !in_list {
                out.push_str("<ul>\n");
                in_list = true;
            }
            out.push_str(&format!("<li>{}</li>\n", md_inline(&t[2..])));
        } else if t.trim().is_empty() {
            close_list(&mut out, &mut in_list);
        } else {
            close_list(&mut out, &mut in_list);
            out.push_str(&format!("<p>{}</p>\n", md_inline(t)));
        }
    }
    close_list(&mut out, &mut in_list);
    out
}

const BLOCK_TAGS: &[&str] = &["br", "p", "div", "li", "tr", "h1", "h2", "h3", "h4", "h5", "h6", "section", "article", "title", "ul", "ol", "table"];

pub fn html_to_text(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let mut s = String::with_capacity(html.len());
    let mut i = 0;
    while i < html.len() {
        if html.as_bytes()[i] == b'<' {
            let l = &lower[i..];
            if l.starts_with("<script") || l.starts_with("<style") {
                let tag = if l.starts_with("<script") { "</script" } else { "</style" };
                i += l.find(tag).map(|e| e + tag.len()).unwrap_or(html.len() - i);
                if html.as_bytes().get(i) == Some(&b'>') {
                    i += 1;
                }
                continue;
            }
            let Some(gt) = html[i..].find('>') else { break };
            let tag = lower[i + 1..i + gt].trim_start_matches('/').trim_start();
            let name: String = tag.chars().take_while(|c| c.is_ascii_alphanumeric()).take(7).collect();
            if BLOCK_TAGS.contains(&name.as_str()) {
                s.push('\n');
            } else if name == "td" || name == "th" {
                s.push('\t');
            }
            i += gt + 1;
        } else {
            let next = html[i..].find('<').map(|p| i + p).unwrap_or(html.len());
            s.push_str(&html_unescape(&html[i..next]));
            i = next;
        }
    }
    let mut out = String::with_capacity(s.len());
    for line in s.lines() {
        let t = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if !t.is_empty() {
            out.push_str(&t);
            out.push('\n');
        }
    }
    out
}

const PAGE_CSS: &str = "body{font-family:Segoe UI,system-ui,sans-serif;max-width:860px;margin:2rem auto;padding:0 1rem;line-height:1.55;color:#1c1c1c}code{background:#f0f0f3;padding:1px 4px;border-radius:4px}pre{background:#f0f0f3;padding:12px;border-radius:8px;overflow:auto}table{border-collapse:collapse}td,th{border:1px solid #ccc;padding:4px 8px}";

pub fn html_page(title: &str, body: &str) -> String {
    format!(
        "<!DOCTYPE html>\n<html lang=\"tr\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{}</title>\n<style>{PAGE_CSS}</style>\n</head>\n<body>\n{body}\n</body>\n</html>\n",
        html_escape(title)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_becomes_html_and_only_safe_links_survive() {
        let md = "# Başlık\n\nMetin **kalın** ve *eğik* ve `kod` [link](https://example.com).\n\n- bir\n- iki\n";
        let html = md_to_html(md);
        assert!(html.contains("<h1>Başlık</h1>"));
        assert!(html.contains("<strong>kalın</strong>"));
        assert!(html.contains("<em>eğik</em>"));
        assert!(html.contains("<code>kod</code>"));
        assert!(html.contains("<a href=\"https://example.com\">link</a>"));
        assert!(html.contains("<li>iki</li>"));
        assert!(!md_to_html("[x](javascript:alert(1))").contains("href"));
        assert!(md_to_html("a < b & c").contains("a &lt; b &amp; c"));
    }

    #[test]
    fn html_becomes_plain_text_without_scripts_or_tags() {
        let doc = "<p>a &amp; b &lt;c&gt; &#x130;ki</p><script>x()</script><br>son";
        assert_eq!(html_to_text(doc), "a & b <c> İki\nson\n");
        assert_eq!(html_unescape("a &unknown; b"), "a &unknown; b");
        assert_eq!(html_unescape("&hellip;&mdash;"), "\u{2026}\u{2014}");
        let page = html_page("Başlık <x>", "<p>gövde</p>");
        assert!(page.contains("<title>Başlık &lt;x&gt;</title>") && page.contains("<meta charset=\"utf-8\">"));
        assert!(html_to_text(&page).contains("gövde"));
    }
}
