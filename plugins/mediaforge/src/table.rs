//! Table and subtitle conversions: CSV / TSV / JSON tables and SRT / WebVTT subtitles.
use crate::json::{self, Json};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Table {
    pub header: Option<Vec<String>>,
    pub rows: Vec<Vec<String>>,
}

fn split_rows(text: &str, sep: char) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    let mut any = false;
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    cell.push('"');
                } else {
                    quoted = false;
                }
            } else {
                cell.push(c);
            }
            continue;
        }
        match c {
            '"' if cell.is_empty() => {
                quoted = true;
                any = true;
            }
            ch if ch == sep => {
                row.push(std::mem::take(&mut cell));
                any = true;
            }
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
                any = false;
            }
            '\n' => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
                any = false;
            }
            ch => {
                cell.push(ch);
                any = true;
            }
        }
    }
    if any || !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows.retain(|r| !(r.len() == 1 && r[0].trim().is_empty()));
    rows
}

pub fn parse_delimited(text: &str, sep: char) -> Table {
    let rows = split_rows(text, sep);
    let mut it = rows.into_iter();
    let header = it.next();
    Table { header, rows: it.collect() }
}

fn cell(s: &str, sep: char) -> String {
    if s.contains(sep) || s.contains('"') || s.contains('\n') || s.contains('\r') || s.starts_with(' ') || s.ends_with(' ') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub fn write_delimited(t: &Table, sep: char) -> String {
    let mut out = String::new();
    let mut line = |r: &[String]| {
        let s = r.iter().map(|c| cell(c, sep)).collect::<Vec<_>>().join(&sep.to_string());
        out.push_str(&s);
        out.push('\n');
    };
    if let Some(h) = &t.header {
        line(h);
    }
    for r in &t.rows {
        line(r);
    }
    out
}

pub fn write_json(t: &Table) -> String {
    let mut out = String::from("[\n");
    let has_header = t.header.is_some();
    let headers = t.header.clone().unwrap_or_default();
    for (ri, r) in t.rows.iter().enumerate() {
        if has_header {
            out.push_str("  {");
            for (i, c) in r.iter().enumerate() {
                let key = headers.get(i).cloned().unwrap_or_else(|| format!("col{}", i + 1));
                if i > 0 {
                    out.push_str(", ");
                }
                out.push_str(&format!("{}: {}", json::quote(&key), json::quote(c)));
            }
            out.push('}');
        } else {
            out.push_str("  [");
            out.push_str(&r.iter().map(|c| json::quote(c)).collect::<Vec<_>>().join(", "));
            out.push(']');
        }
        if ri + 1 < t.rows.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("]\n");
    out
}

pub fn parse_json_table(text: &str) -> Result<Table, String> {
    let Json::Arr(items) = json::parse(text)? else {
        return Ok(Table { header: Some(vec!["value".into()]), rows: vec![vec![json::parse(text)?.scalar()]] });
    };
    let mut header: Vec<String> = Vec::new();
    let mut rows: Vec<Vec<String>> = Vec::new();
    for item in &items {
        match item {
            Json::Obj(o) => {
                for (k, _) in o {
                    if !header.contains(k) {
                        header.push(k.clone());
                    }
                }
                let mut row = Vec::with_capacity(header.len());
                for key in &header {
                    row.push(o.iter().find(|(k, _)| k == key).map(|(_, v)| v.scalar()).unwrap_or_default());
                }
                rows.push(row);
            }
            Json::Arr(a) => rows.push(a.iter().map(|v| v.scalar()).collect()),
            other => rows.push(vec![other.scalar()]),
        }
    }
    let mixed = items.iter().any(|x| matches!(x, Json::Obj(_)));
    if mixed {
        for r in &mut rows {
            r.resize(header.len().max(r.len()), String::new());
        }
        Ok(Table { header: Some(header), rows })
    } else {
        Ok(Table { header: None, rows })
    }
}

/// Text with lines as one-column rows (used when a plain text file is converted to csv/tsv/json).
pub fn lines_table(text: &str) -> Table {
    Table { header: None, rows: text.lines().map(|l| vec![l.to_string()]).collect() }
}

// ---- subtitles ----

#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    pub start: u64,
    pub end: u64,
    pub text: String,
}

/// `HH:MM:SS,mmm` or `MM:SS.mmm` to milliseconds.
pub fn parse_ts(s: &str) -> Option<u64> {
    let s = s.trim().replace(',', ".");
    let (hms, frac) = s.split_once('.').unwrap_or((s.as_str(), "0"));
    let parts: Vec<&str> = hms.split(':').collect();
    let (h, m, sec): (u64, u64, u64) = match parts.as_slice() {
        [h, m, s] => (h.parse().ok()?, m.parse().ok()?, s.parse().ok()?),
        [m, s] => (0, m.parse().ok()?, s.parse().ok()?),
        _ => return None,
    };
    let ms: u64 = format!("{:0<3}", &frac[..frac.len().min(3)]).parse().ok()?;
    Some(((h * 60 + m) * 60 + sec) * 1000 + ms)
}

pub fn fmt_ts(ms: u64, sep: char) -> String {
    format!("{:02}:{:02}:{:02}{sep}{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

pub fn parse_subs(text: &str, vtt: bool) -> Vec<Cue> {
    let mut cues = Vec::new();
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    for block in text.split("\n\n") {
        let lines: Vec<&str> = block.lines().map(str::trim_end).filter(|l| !l.trim().is_empty()).collect();
        if lines.is_empty() {
            continue;
        }
        if vtt && lines[0].trim().starts_with("WEBVTT") {
            continue;
        }
        let Some(pos) = lines.iter().position(|l| l.contains("-->")) else { continue };
        let (a, b) = lines[pos].split_once("-->").unwrap();
        let (Some(start), Some(end)) = (parse_ts(a), parse_ts(b.split_whitespace().next().unwrap_or(""))) else { continue };
        let body = lines[pos + 1..].join("\n");
        cues.push(Cue { start, end, text: body });
    }
    cues
}

pub fn write_srt(cues: &[Cue]) -> String {
    let mut out = String::new();
    for (i, c) in cues.iter().enumerate() {
        out.push_str(&format!("{}\n{} --> {}\n{}\n\n", i + 1, fmt_ts(c.start, ','), fmt_ts(c.end, ','), c.text));
    }
    out
}

pub fn write_vtt(cues: &[Cue]) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for c in cues {
        out.push_str(&format!("{} --> {}\n{}\n\n", fmt_ts(c.start, '.'), fmt_ts(c.end, '.'), c.text));
    }
    out
}

pub fn subs_text(cues: &[Cue]) -> String {
    let mut out = String::new();
    for c in cues {
        out.push_str(&c.text);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_round_trip_with_quotes_and_commas() {
        let src = "name,note\r\nAnn,\"a, b\"\r\nBob,\"say \"\"hi\"\"\"\r\n";
        let t = parse_delimited(src, ',');
        assert_eq!(t.header.as_deref(), Some(&["name".to_string(), "note".to_string()][..]));
        assert_eq!(t.rows, vec![vec!["Ann".to_string(), "a, b".into()], vec!["Bob".into(), "say \"hi\"".into()]]);
        let out = write_delimited(&t, '\t');
        assert!(out.contains("Ann\ta, b\n"));
        let back = parse_delimited(&out, '\t');
        assert_eq!(back.rows[1][1], "say \"hi\"");
    }

    #[test]
    fn json_table_round_trip() {
        let t = Table { header: Some(vec!["ad".into(), "sayı".into()]), rows: vec![vec!["Ali".into(), "1".into()], vec!["\"V\"".into(), "".into()]] };
        let j = write_json(&t);
        let back = parse_json_table(&j).unwrap();
        assert_eq!(back.header, t.header);
        assert_eq!(back.rows, t.rows);
        let flat = parse_json_table("[[1,2],[3,4]]").unwrap();
        assert_eq!(flat.header, None);
        assert_eq!(flat.rows[1], vec!["3".to_string(), "4".to_string()]);
        let mut cols = parse_json_table(r#"[{"a":1,"b":"x"},{"a":2,"c":true}]"#).unwrap();
        cols.rows.iter_mut().for_each(|r| r.iter_mut().for_each(|c| *c = c.clone()));
        assert_eq!(cols.header.as_deref(), Some(&["a".to_string(), "b".into(), "c".into()][..]));
        assert_eq!(cols.rows[1], vec!["2".to_string(), "".to_string(), "true".to_string()]);
    }

    #[test]
    fn srt_and_vtt_convert_both_ways() {
        let srt = "1\r\n00:00:01,000 --> 00:00:02,500\r\nMerhaba\r\n\r\n2\r\n00:00:03,000 --> 00:00:04,000\r\nİki satır\r\nikinci\r\n";
        let cues = parse_subs(srt, false);
        assert_eq!(cues.len(), 2);
        assert_eq!((cues[0].start, cues[0].end), (1000, 2500));
        assert_eq!(cues[1].text, "İki satır\nikinci");
        let vtt = write_vtt(&cues);
        assert!(vtt.starts_with("WEBVTT\n\n00:00:01.000 --> 00:00:02.500\nMerhaba"));
        let back = parse_subs(&vtt, true);
        assert_eq!(back, cues);
        let srt2 = write_srt(&back);
        assert_eq!(parse_subs(&srt2, false), cues);
        assert_eq!(parse_ts("01:02.250"), Some(62_250));
        assert_eq!(fmt_ts(3_723_004, ','), "01:02:03,004");
        assert!(parse_ts("abc").is_none());
        assert_eq!(subs_text(&cues), "Merhaba\nİki satır\nikinci\n");
    }
}
