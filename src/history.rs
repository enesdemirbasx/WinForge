//! Operations history: one line per finished install / update / remove / rollback run, kept in
//! `%ProgramData%\plugin-launcher\history.txt`. Plain text, tab separated, escaped; no JSON dependency.
//! A test target, `std` only.

use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
};

/// How many records the file keeps (oldest are dropped on append).
pub(crate) const KEEP: usize = 50;
/// Rewrite the file when it grows past this size.
pub(crate) const MAX_BYTES: u64 = 256 * 1024;

/// One component touched by a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Item {
    pub(crate) name: String,
    pub(crate) install: bool,
    pub(crate) ok: bool,
    pub(crate) err: String,
}

/// One run: its transaction id, when, what, and what came of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Record {
    pub(crate) id: String,
    pub(crate) ts: u64,
    pub(crate) action: String,
    pub(crate) rolled_back: bool,
    pub(crate) items: Vec<Item>,
}

/// Transaction id: unix seconds in hex and a counter inside that second.
pub(crate) fn new_id(ts: u64, seq: u64) -> String {
    format!("{ts:x}-{seq}")
}

fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str(r"\\"),
            '\t' => out.push_str(r"\t"),
            '\n' => out.push_str(r"\n"),
            '\r' => out.push_str(r"\r"),
            ';' => out.push_str(r"\;"),
            '!' => out.push_str(r"\!"),
            _ => out.push(c),
        }
    }
    out
}

fn unesc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some(o) => out.push(o),
            None => out.push('\\'),
        }
    }
    out
}

fn split_items(s: &str) -> Vec<&str> {
    let (mut out, mut start, mut esc) = (Vec::new(), 0, false);
    for (i, c) in s.char_indices() {
        if esc {
            esc = false;
            continue;
        }
        match c {
            '\\' => esc = true,
            ';' => {
                out.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

/// One record as a line (no trailing newline).
pub(crate) fn encode(r: &Record) -> String {
    let mut s = format!("{}\t{}\t{}\t{}\t", r.id, r.ts, esc(&r.action), u8::from(r.rolled_back));
    for (k, it) in r.items.iter().enumerate() {
        if k > 0 {
            s.push(';');
        }
        s.push(if it.install { '+' } else { '-' });
        s.push_str(&esc(&it.name));
        if !it.ok || !it.err.is_empty() {
            s.push('!');
            s.push_str(&esc(&it.err));
        }
    }
    s
}

/// Parses one line; `None` for a blank or damaged line.
pub(crate) fn decode(line: &str) -> Option<Record> {
    let mut f = line.splitn(5, '\t');
    let id = f.next()?.trim();
    if id.is_empty() {
        return None;
    }
    let ts: u64 = f.next()?.trim().parse().ok()?;
    let action = unesc(f.next()?);
    let rolled_back = f.next()?.trim() == "1";
    let mut items = Vec::new();
    for part in split_items(f.next().unwrap_or("")) {
        let (install, rest) = match part.as_bytes().first()? {
            b'+' => (true, &part[1..]),
            b'-' => (false, &part[1..]),
            _ => return None,
        };
        let (name, ok, err) = match rest.find('!') {
            Some(p) => (unesc(&rest[..p]), false, unesc(&rest[p + 1..])),
            None => (unesc(rest), true, String::new()),
        };
        if name.is_empty() {
            return None;
        }
        items.push(Item { name, install, ok, err });
    }
    Some(Record { id: id.to_string(), ts, action, rolled_back, items })
}

/// Last `KEEP` records, oldest first. Missing file gives an empty list; damaged lines are skipped.
pub(crate) fn load(path: &Path) -> Vec<Record> {
    let Ok(text) = fs::read_to_string(path) else { return Vec::new() };
    let mut v: Vec<Record> = text.lines().filter_map(decode).collect();
    if v.len() > KEEP {
        v.drain(..v.len() - KEEP);
    }
    v
}

/// The newest record, if any.
pub(crate) fn last(path: &Path) -> Option<Record> {
    load(path).pop()
}

/// The id a new record gets: the time plus a counter that keeps ids apart inside one second.
pub(crate) fn next_id(ts: u64, prev: Option<&str>) -> String {
    let seq = prev.and_then(|p| p.strip_prefix(&format!("{ts:x}-"))).and_then(|s| s.parse::<u64>().ok()).map_or(0, |n| n + 1);
    new_id(ts, seq)
}

/// Appends a record; rewrites the file with the last `KEEP` lines when it grew past `MAX_BYTES`.
pub(crate) fn append(path: &Path, r: &Record) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut f = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(f, "{}", encode(r))?;
    drop(f);
    if fs::metadata(path).is_ok_and(|m| m.len() > MAX_BYTES) {
        let mut v = load(path);
        if v.len() > KEEP {
            v.drain(..v.len() - KEEP);
        }
        let text: String = v.iter().map(|x| format!("{}\n", encode(x))).collect();
        fs::write(path, text)?;
    }
    Ok(())
}

/// Marks the record with this id as rolled back; `Ok(false)` when no record has that id.
pub(crate) fn set_rolled_back(path: &Path, id: &str) -> std::io::Result<bool> {
    let Ok(text) = fs::read_to_string(path) else { return Ok(false) };
    let (mut found, mut out) = (false, String::with_capacity(text.len()));
    for line in text.lines() {
        match decode(line) {
            Some(mut r) if r.id == id => {
                r.rolled_back = true;
                found = true;
                out.push_str(&encode(&r));
            }
            _ => out.push_str(line),
        }
        out.push('\n');
    }
    if found {
        fs::write(path, out)?;
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("winforge-history-{}-{}", std::process::id(), name));
        let _ = fs::remove_file(&p);
        p
    }

    fn item(name: &str, install: bool, err: &str) -> Item {
        Item { name: name.to_string(), install, ok: err.is_empty(), err: err.to_string() }
    }

    #[test]
    fn roundtrip_plain() {
        let r = Record {
            id: new_id(1700000000, 0),
            ts: 1700000000,
            action: "install".into(),
            rolled_back: false,
            items: vec![item("topbar", true, ""), item("debloat", true, "access denied"), item("purge", false, "")],
        };
        let line = encode(&r);
        assert!(!line.contains('\n'));
        assert_eq!(decode(&line), Some(r));
    }

    #[test]
    fn roundtrip_with_separators_in_text() {
        let r = Record {
            id: "x-1".into(),
            ts: 1,
            action: "install".into(),
            rolled_back: true,
            items: vec![item("rust-search", false, "failed; reason\twith\nlines\\and!bang")],
        };
        let r2 = decode(&encode(&r)).unwrap();
        assert_eq!(r2, r);
        assert!(!r2.items[0].ok);
        assert!(r2.rolled_back);
    }

    #[test]
    fn damaged_lines_are_skipped() {
        assert_eq!(decode(""), None);
        assert_eq!(decode("garbage"), None);
        assert_eq!(decode("\t5\tinstall\t0\t+x"), None);
        assert_eq!(decode("id\tnotanumber\tinstall\t0\t+x"), None);
        assert_eq!(decode("id\t5\tinstall\t0\t?name"), None);
        assert_eq!(decode("id\t5\tinstall\t0\t+"), None);
        let ok = decode("id\t5\tinstall\t0\t").unwrap();
        assert!(ok.items.is_empty() && !ok.rolled_back);
    }

    #[test]
    fn append_load_last_and_cap() {
        let p = tmp("cap");
        assert!(load(&p).is_empty());
        assert!(last(&p).is_none());
        for k in 0..(KEEP as u64 + 5) {
            let r = Record { id: new_id(1000 + k, 0), ts: 1000 + k, action: "install".into(), rolled_back: false, items: vec![item("wintools", true, "")] };
            append(&p, &r).unwrap();
        }
        let v = load(&p);
        assert_eq!(v.len(), KEEP);
        assert_eq!(v.first().unwrap().ts, 1000 + 5);
        assert_eq!(last(&p).unwrap().ts, 1000 + KEEP as u64 + 4);
        fs::write(&p, format!("{}\nbroken\n", encode(&v[0]))).unwrap();
        assert_eq!(load(&p).len(), 1);
        let _ = fs::remove_file(&p);
    }

    #[test]
    fn set_rolled_back_marks_only_that_record() {
        let p = tmp("mark");
        let a = Record { id: "a-0".into(), ts: 1, action: "install".into(), rolled_back: false, items: vec![item("topbar", true, "")] };
        let b = Record { id: "b-0".into(), ts: 2, action: "rollback".into(), rolled_back: true, items: vec![] };
        append(&p, &a).unwrap();
        append(&p, &b).unwrap();
        assert!(set_rolled_back(&p, "a-0").unwrap());
        let v = load(&p);
        assert!(v[0].rolled_back && v[1].rolled_back);
        assert!(!set_rolled_back(&p, "missing").unwrap());
        assert_eq!(load(&p), v);
        let _ = fs::remove_file(&p);
    }

    #[test]
    fn ids_are_unique_inside_a_second() {
        let a = next_id(42, None);
        let b = next_id(42, Some(&a));
        let c = next_id(42, Some(&b));
        assert_eq!((a.as_str(), b.as_str(), c.as_str()), ("2a-0", "2a-1", "2a-2"));
        assert_eq!(next_id(43, Some(&c)), "2b-0");
    }
}
