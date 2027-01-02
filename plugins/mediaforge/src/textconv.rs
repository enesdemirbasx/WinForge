//! The text side of the converter: picks the right reader/writer for the source and destination.
use crate::codec;
use crate::formats::{Backend, Format};
use crate::markup::{self, html_escape, html_page};
use crate::table;
use std::path::Path;

fn ext_of(path: &Path) -> String {
    path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase()
}

fn stem_of(path: &Path) -> &str {
    path.file_stem().and_then(|s| s.to_str()).unwrap_or("document")
}

fn is_subs(ext: &str) -> bool {
    ext == "srt" || ext == "vtt"
}

/// Subtitles as a table, used by `json`.
fn subs_table(text: &str, ext: &str) -> table::Table {
    let cues = table::parse_subs(text, ext == "vtt");
    table::Table {
        header: Some(vec!["start".into(), "end".into(), "text".into()]),
        rows: cues.iter().map(|c| vec![table::fmt_ts(c.start, '.'), table::fmt_ts(c.end, '.'), c.text.clone()]).collect(),
    }
}

fn csv_as_html(text: &str, ext: &str, title: &str) -> String {
    let t = table::parse_delimited(text, if ext == "csv" { ',' } else { '\t' });
    let mut body = String::from("<table>\n");
    for r in t.header.iter().chain(t.rows.iter()) {
        body.push_str("<tr>");
        for c in r {
            body.push_str(&format!("<td>{}</td>", html_escape(c)));
        }
        body.push_str("</tr>\n");
    }
    body.push_str("</table>\n");
    html_page(title, &body)
}

/// The new text of a text-to-text conversion (before encoding).
fn to_text(text: &str, ext: &str, dst: &str, title: &str, src_name: &str) -> Result<String, String> {
    match dst {
        "txt" => match ext {
            "html" | "htm" | "xhtml" => Ok(markup::html_to_text(text)),
            "md" | "markdown" => Ok(markup::html_to_text(&markup::md_to_html(text))),
            "srt" | "vtt" => Ok(table::subs_text(&table::parse_subs(text, ext == "vtt"))),
            "json" => Ok(table::parse_json_table(text).map(|t| table::write_delimited(&t, '\t')).unwrap_or_else(|_| text.to_string())),
            _ => Ok(text.replace("\r\n", "\n").replace('\r', "\n")),
        },
        "md" => match ext {
            "html" | "htm" | "xhtml" => Ok(markup::html_to_text(text)),
            "srt" | "vtt" => Ok(table::subs_text(&table::parse_subs(text, ext == "vtt"))),
            _ => Ok(text.replace("\r\n", "\n")),
        },
        "html" => Ok(match ext {
            "md" | "markdown" => html_page(title, &markup::md_to_html(text)),
            "csv" | "tsv" => csv_as_html(text, ext, title),
            "txt" | "" => {
                let body: String = text.lines().map(|l| format!("<p>{}</p>", html_escape(l))).collect::<Vec<_>>().join("\n");
                html_page(title, &body)
            }
            _ => html_page(title, &format!("<pre>{}</pre>", html_escape(text))),
        }),
        "json" => Ok(match ext {
            "csv" => table::write_json(&table::parse_delimited(text, ',')),
            "tsv" => table::write_json(&table::parse_delimited(text, '\t')),
            "srt" | "vtt" => table::write_json(&subs_table(text, ext)),
            _ => table::write_json(&table::lines_table(text)),
        }),
        "csv" | "tsv" => {
            let sep = if dst == "csv" { ',' } else { '\t' };
            match ext {
                "json" => Ok(table::write_delimited(&table::parse_json_table(text)?, sep)),
                "csv" => Ok(table::write_delimited(&table::parse_delimited(text, ','), sep)),
                "tsv" => Ok(table::write_delimited(&table::parse_delimited(text, '\t'), sep)),
                _ => Err(format!("{} -> {}: {src_name} is not a table file", ext, dst)),
            }
        }
        "srt" | "vtt" => {
            if !is_subs(ext) {
                return Err(format!("{ext} -> {dst}: {src_name} is not a subtitle file"));
            }
            let cues = table::parse_subs(text, ext == "vtt");
            if cues.is_empty() {
                return Err(format!("no subtitle cues found in {src_name}"));
            }
            Ok(if dst == "srt" { table::write_srt(&cues) } else { table::write_vtt(&cues) })
        }
        other => Err(format!("unsupported text format {other}")),
    }
}

/// Converts any file to a text-kind destination (`txt`, `md`, `html`, `json`, `csv`, `tsv`, `srt`, `vtt`, `b64`, `hex`).
pub fn convert(input: &[u8], src: &Path, dst: &Format, enc: &str) -> Result<Vec<u8>, String> {
    debug_assert_eq!(dst.backend, Backend::Text);
    match dst.id {
        "b64" => return Ok(codec::b64_encode(input).into_bytes()),
        "hex" => return Ok(codec::hex_dump(input).into_bytes()),
        _ => {}
    }
    let (text, _) = codec::decode(input);
    let ext = ext_of(src);
    let src_name = src.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let out = to_text(&text, &ext, dst.id, stem_of(src), &src_name)?;
    Ok(codec::encode(&out, enc))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats;

    fn cv(data: &[u8], from: &str, to: &str) -> Result<String, String> {
        convert(data, Path::new(from), formats::find(to).unwrap(), "utf8").map(|v| String::from_utf8_lossy(&v).into_owned())
    }

    #[test]
    fn markdown_html_and_plain_text_convert() {
        let md = "# Başlık\n\nMetin **kalın** ve *eğik* ve `kod` [link](https://example.com).\n\n- bir\n- iki\n";
        let page = cv(md.as_bytes(), "a.md", "html").unwrap();
        assert!(page.contains("<title>a</title>") && page.contains("<h1>Başlık</h1>") && page.contains("<li>iki</li>"));
        let text = cv(page.as_bytes(), "a.html", "txt").unwrap();
        assert!(text.contains("Başlık") && text.contains("link") && !text.contains("<h1>"));
        assert!(cv(md.as_bytes(), "a.md", "txt").unwrap().contains("kalın"));
        let txt = cv("bir <şey>\nikinci".as_bytes(), "not.txt", "html").unwrap();
        assert!(txt.contains("<p>bir &lt;şey&gt;</p>") && txt.contains("<p>ikinci</p>"));
        let code = cv("fn main() {}".as_bytes(), "main.rs", "html").unwrap();
        assert!(code.contains("<pre>fn main() {}"));
    }

    #[test]
    fn tables_and_subtitles_convert_by_extension() {
        let csv = b"ad,not\nAli,\"1, 2\"\n";
        let j = cv(csv, "veri.csv", "json").unwrap();
        assert!(j.contains("\"ad\": \"Ali\"") && j.contains("\"1, 2\""));
        assert_eq!(cv(j.as_bytes(), "veri.json", "tsv").unwrap(), "ad\tnot\nAli\t1, 2\n");
        assert_eq!(cv(j.as_bytes(), "veri.json", "csv").unwrap(), "ad,not\nAli,\"1, 2\"\n");
        let html = cv(csv, "veri.csv", "html").unwrap();
        assert!(html.contains("<td>Ali</td>") && html.contains("<td>1, 2</td>"));
        assert!(cv(csv, "veri.csv", "srt").unwrap_err().contains("not a subtitle"));
        let srt = b"1\n00:00:01,000 --> 00:00:02,000\nSelam\n";
        let vtt = cv(srt, "a.srt", "vtt").unwrap();
        assert!(vtt.starts_with("WEBVTT") && vtt.contains("00:00:01.000 --> 00:00:02.000"));
        assert_eq!(cv(vtt.as_bytes(), "a.vtt", "txt").unwrap(), "Selam\n");
        assert_eq!(cv(srt, "a.srt", "srt").unwrap(), "1\n00:00:01,000 --> 00:00:02,000\nSelam\n\n");
        let sj = cv(srt, "a.srt", "json").unwrap();
        assert!(sj.contains("\"start\": \"00:00:01.000\"") && sj.contains("\"text\": \"Selam\""));
    }

    #[test]
    fn binary_destinations_and_encodings() {
        let b = cv(b"hi", "a.bin", "b64").unwrap();
        assert_eq!(b, "aGk=\r\n");
        assert!(cv(b"hi", "a.bin", "hex").unwrap().contains("68 69"));
        let bom = convert("abc".as_bytes(), Path::new("a.txt"), formats::find("txt").unwrap(), "utf16le").unwrap();
        assert_eq!(&bom[..2], &[0xFF, 0xFE]);
        assert!(!cv(b"{}", "a.json", "csv").unwrap().is_empty());
    }
}
