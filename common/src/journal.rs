//! The installer's change journal, one file per plugin: every system value a plugin changes is written down, old value first,
//! BEFORE the change; uninstall plays it back newest first. So the oldest line of a value holds the original (an update records
//! nothing new) and one playback restores everything. One change per line, the last field may contain `|`:
//!   reg|<key>|<name>|-              the value did not exist: undo deletes it
//!   reg|<key>|<name>|<TYPE>|<data>  undo writes it back (reg add /t TYPE /d data)
//!   svc|<name>|<mode>               undo: sc config <name> start= <mode>
//!   applied|reg|<key>|<name>|-      what the plugin wrote instead: the value was removed
//!   applied|reg|<key>|<name>|<TYPE>|<data>  what the plugin wrote instead
//!   applied|svc|<name>|<mode>       the start mode the plugin wrote instead
//!   tx|<id>                         the transaction (history id, e.g. `6790a1b2-0`) the lines after it belong to
//! The `applied` line is optional (journals from before it have none): with it an undo restores only while the value
//! still holds what the plugin wrote, and leaves a value changed by hand since alone. The `tx` line is optional too:
//! records before any `tx` line (and in journals from before it) carry no transaction id.

#[derive(Debug, PartialEq, Clone)]
pub enum Entry {
    Reg { key: String, name: String, old: Option<(String, String)> },
    Svc { name: String, mode: String },
}

/// What a plugin wrote for one entry; a rollback restores only while the current state still equals this.
#[derive(Debug, PartialEq, Clone, Eq)]
pub enum Applied {
    /// Registry value: (type, data); None = the value was removed.
    Reg(Option<(String, String)>),
    /// Service start mode (`auto`, `delayed-auto`, `demand`, `disabled`).
    Svc(String),
}

/// One journal change: the old state to put back, (when known) what was written in its place and the transaction
/// that last wrote it.
#[derive(Debug, PartialEq, Clone)]
pub struct Record {
    pub entry: Entry,
    pub applied: Option<Applied>,
    pub tx: Option<String>,
}

/// The journal line naming the transaction the following records belong to; None when the id cannot be stored.
pub fn tx_line(id: &str) -> Option<String> {
    (!id.is_empty() && !id.contains(['\r', '\n', '|'])).then(|| format!("tx|{id}"))
}

/// The old value of a journal entry as a state to compare a current reading with.
pub fn old_state(e: &Entry) -> Applied {
    match e {
        Entry::Reg { old, .. } => Applied::Reg(old.clone()),
        Entry::Svc { mode, .. } => Applied::Svc(mode.clone()),
    }
}

/// Same value or service state. Registry types and service modes compare without case; data exactly.
pub fn same(a: &Applied, b: &Applied) -> bool {
    match (a, b) {
        (Applied::Reg(None), Applied::Reg(None)) => true,
        (Applied::Reg(Some((ta, da))), Applied::Reg(Some((tb, db)))) => ta.eq_ignore_ascii_case(tb) && da == db,
        (Applied::Svc(a), Applied::Svc(b)) => a.eq_ignore_ascii_case(b),
        _ => false,
    }
}

/// Types reg.exe writes back exactly from what `reg query` printed (DWORD data is kept as decimal).
const TYPES: [&str; 3] = ["REG_SZ", "REG_EXPAND_SZ", "REG_DWORD"];
/// Service start modes `sc config start=` accepts.
const MODES: [&str; 4] = ["auto", "delayed-auto", "demand", "disabled"];

impl Entry {
    /// The journal line; None when the entry cannot be stored faithfully (then the change must not be made).
    pub fn line(&self) -> Option<String> {
        let ok = |s: &str| !s.contains(['\r', '\n']);
        match self {
            Entry::Reg { key, name, old } => {
                // shortcut: no default values ((Default) prints localized text when unset), add them when a plugin needs one
                if name.is_empty() || !ok(key) || !ok(name) || key.contains('|') || name.contains('|') {
                    return None;
                }
                match old {
                    None => Some(format!("reg|{key}|{name}|-")),
                    Some((ty, d)) if TYPES.contains(&ty.as_str()) && ok(d) => Some(format!("reg|{key}|{name}|{ty}|{d}")),
                    Some(_) => None,
                }
            }
            Entry::Svc { name, mode } => (ok(name) && !name.contains('|') && MODES.contains(&mode.as_str())).then(|| format!("svc|{name}|{mode}")),
        }
    }

    pub fn parse(l: &str) -> Option<Entry> {
        let f: Vec<&str> = l.trim_end_matches(['\r', '\n']).splitn(5, '|').collect();
        let s = |i: usize| f[i].to_string();
        match f.as_slice() {
            ["reg", _, n, "-"] if !n.is_empty() => Some(Entry::Reg { key: s(1), name: s(2), old: None }),
            ["reg", _, n, ty, _] if !n.is_empty() && TYPES.contains(ty) => Some(Entry::Reg { key: s(1), name: s(2), old: Some((s(3), s(4))) }),
            ["svc", _, _] => Some(Entry::Svc { name: s(1), mode: s(2) }).filter(|e| e.line().is_some()),
            _ => None,
        }
    }

    /// The `applied` line for what was written in place of this entry; None when the pair cannot be stored faithfully.
    pub fn applied_line(&self, applied: &Applied) -> Option<String> {
        let ok = |s: &str| !s.contains(['\r', '\n', '|']);
        match (self, applied) {
            (Entry::Reg { key, name, .. }, Applied::Reg(None)) if ok(key) && !name.is_empty() && ok(name) => {
                Some(format!("applied|reg|{key}|{name}|-"))
            }
            (Entry::Reg { key, name, .. }, Applied::Reg(Some((ty, d)))) if ok(key) && !name.is_empty() && ok(name) && TYPES.contains(&ty.as_str()) && !d.contains(['\r', '\n']) => {
                Some(format!("applied|reg|{key}|{name}|{ty}|{d}"))
            }
            (Entry::Svc { name, .. }, Applied::Svc(mode)) if ok(name) && MODES.contains(&mode.as_str()) => Some(format!("applied|svc|{name}|{mode}")),
            _ => None,
        }
    }

    /// Both describe the same value or service: the later one is not recorded.
    pub fn same(&self, o: &Entry) -> bool {
        match (self, o) {
            (Entry::Reg { key: a, name: b, .. }, Entry::Reg { key: c, name: d, .. }) => a.eq_ignore_ascii_case(c) && b.eq_ignore_ascii_case(d),
            (Entry::Svc { name: a, .. }, Entry::Svc { name: b, .. }) => a.eq_ignore_ascii_case(b),
            _ => false,
        }
    }
}

/// The entry and what was written, from an `applied` line.
fn parse_applied(l: &str) -> Option<(Entry, Applied)> {
    let s = l.trim_end_matches(['\r', '\n']);
    let f: Vec<&str> = s.splitn(6, '|').collect();
    let e = |key: &str, name: &str, old| Entry::Reg { key: key.into(), name: name.into(), old };
    match f.as_slice() {
        ["applied", "reg", k, n, "-"] if !k.contains(['\r', '\n']) && !n.is_empty() && !n.contains(['\r', '\n']) => {
            Some((e(k, n, None), Applied::Reg(None)))
        }
        ["applied", "reg", k, n, ty, d] if !n.is_empty() && !k.contains(['\r', '\n']) && !n.contains(['\r', '\n']) && TYPES.contains(ty) && !d.contains('\r') => {
            Some((e(k, n, None), Applied::Reg(Some((ty.to_string(), d.to_string())))))
        }
        ["applied", "svc", n, m] => {
            let entry = Entry::Svc { name: n.to_string(), mode: m.to_string() };
            (!n.contains(['\r', '\n']) && entry.line().is_some()).then(|| (entry, Applied::Svc(m.to_string())))
        }
        _ => None,
    }
}

/// Every record, oldest first, with the last `applied` line for an entry attached to it and the `tx` line that was
/// open when it was last written. Returns the one-based line number if a record is malformed, a `tx` line is bad or
/// an `applied` line names no entry before it.
pub fn parse_all(text: &str) -> Result<Vec<Record>, usize> {
    let mut out: Vec<Record> = Vec::new();
    let mut cur_tx: Option<String> = None;
    for (i, line) in text.split_inclusive('\n').enumerate() {
        let l = line.strip_suffix('\n').ok_or(i + 1)?; // a record without its newline may be half written
        if let Some(id) = l.strip_prefix("tx|") {
            if tx_line(id).as_deref() != Some(l) {
                return Err(i + 1);
            }
            cur_tx = Some(id.to_string());
        } else if let Some(entry) = Entry::parse(l) {
            out.push(Record { entry, applied: None, tx: cur_tx.clone() });
        } else if let Some((target, applied)) = parse_applied(l) {
            let r = out.iter_mut().rev().find(|r| r.entry.same(&target)).ok_or(i + 1)?;
            r.applied = Some(applied);
            if cur_tx.is_some() {
                r.tx = cur_tx.clone();
            }
        } else {
            return Err(i + 1);
        }
    }
    Ok(out)
}

/// `sc config` start mode from a service's Start and DelayedAutostart values. None = boot/system driver or unknown: never touched.
pub fn svc_mode(start: Option<u32>, delayed: Option<u32>) -> Option<&'static str> {
    match (start?, delayed.unwrap_or(0)) {
        (2, 0) => Some("auto"),
        (2, _) => Some("delayed-auto"),
        (3, _) => Some("demand"),
        (4, _) => Some("disabled"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reg(old: Option<(&str, &str)>) -> Entry {
        Entry::Reg { key: r"HKLM\SOFTWARE\X".into(), name: "Debugger".into(), old: old.map(|(t, d)| (t.into(), d.into())) }
    }

    #[test]
    fn lines_round_trip() {
        for e in [reg(None), reg(Some(("REG_SZ", r#""C:\a|b.exe" /x"#))), reg(Some(("REG_DWORD", "26"))), Entry::Svc { name: "WSearch".into(), mode: "delayed-auto".into() }] {
            assert_eq!(Entry::parse(&e.line().unwrap()), Some(e));
        }
    }

    fn rec(entry: Entry, applied: Option<Applied>) -> Record {
        Record { entry, applied, tx: None }
    }

    #[test]
    fn a_tx_line_tags_the_records_after_it_and_the_last_applied_line() {
        let text = "reg|K|A|-\ntx|1-0\nreg|K|B|-\napplied|reg|K|A|REG_SZ|x\ntx|1-1\napplied|reg|K|B|REG_SZ|y\nsvc|S|auto\n";
        // a record before any tx line carries none
        assert_eq!(parse_all("reg|K|A|-\n").unwrap()[0].tx, None);
        let got = parse_all(text).unwrap();
        assert_eq!(got.iter().map(|r| r.tx.as_deref()).collect::<Vec<_>>(), vec![Some("1-0"), Some("1-1"), Some("1-1")]);
        assert_eq!(got[1].applied, Some(Applied::Reg(Some(("REG_SZ".into(), "y".into())))));
        assert_eq!(got[2].applied, None);
        assert_eq!(tx_line("1-0"), Some("tx|1-0".into()));
        assert_eq!(tx_line(""), None);
        assert_eq!(tx_line("a|b"), None);
        assert_eq!(tx_line("a\nb"), None);
        assert_eq!(parse_all("tx|\n"), Err(1));
        assert_eq!(parse_all("tx|a|b\n"), Err(1));
        assert_eq!(parse_all("tx|1-0"), Err(1));
        assert_eq!(parse_all("tx|1-0\ngarbage\n"), Err(2));
    }

    #[test]
    fn reads_empty_journal_and_crlf_records_in_order() {
        assert_eq!(parse_all(""), Ok(vec![]));
        assert_eq!(parse_all("reg|K|V|REG_SZ|a|b\r\nsvc|S|auto\r\n").unwrap(), vec![
            rec(Entry::Reg { key: "K".into(), name: "V".into(), old: Some(("REG_SZ".into(), "a|b".into())) }, None),
            rec(Entry::Svc { name: "S".into(), mode: "auto".into() }, None),
        ]);
    }

    #[test]
    fn an_applied_line_rides_with_its_entry_and_the_last_one_wins() {
        let text = "reg|K|V|REG_DWORD|1\napplied|reg|K|V|REG_DWORD|0\napplied|reg|K|V|REG_DWORD|2\nsvc|S|auto\napplied|svc|S|disabled\n";
        let got = parse_all(text).unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].applied, Some(Applied::Reg(Some(("REG_DWORD".into(), "2".into())))));
        assert_eq!(got[1].applied, Some(Applied::Svc("disabled".into())));
        assert_eq!(reg(None).applied_line(&Applied::Reg(None)), Some("applied|reg|HKLM\\SOFTWARE\\X|Debugger|-".into()));
        assert_eq!(parse_all("reg|K|V|-\napplied|reg|k|v|REG_SZ|a|b\n").unwrap()[0].applied, Some(Applied::Reg(Some(("REG_SZ".into(), "a|b".into())))));
        assert_eq!(parse_all("reg|K|V|-\napplied|reg|K|V|REG_BINARY|00\n"), Err(2));
        assert_eq!(parse_all("applied|svc|S|disabled\n"), Err(1));
        assert_eq!(parse_all("applied|svc|S|boot\n"), Err(1));
    }

    #[test]
    fn rejects_the_entire_journal_when_a_record_is_invalid_or_incomplete() {
        assert_eq!(parse_all("reg|K|V|-\r\ngarbage\nsvc|S|auto\n"), Err(2));
        assert_eq!(parse_all("svc|S|boot\n"), Err(1));
        assert_eq!(parse_all("svc|S|auto\nreg|K|V|REG_SZ|partial"), Err(2));
    }

    #[test]
    fn refuses_what_it_cannot_restore() {
        assert_eq!(reg(Some(("REG_BINARY", "00ff"))).line(), None);
        assert_eq!(reg(Some(("REG_SZ", "a\nb"))).line(), None);
        assert_eq!(Entry::Reg { key: "K".into(), name: "".into(), old: None }.line(), None);
        assert_eq!(Entry::Svc { name: "S".into(), mode: "boot".into() }.line(), None);
        assert_eq!(Entry::parse("svc|S|boot"), None);
        assert_eq!(Entry::parse("reg|K|V|REG_BINARY|00"), None);
    }

    #[test]
    fn same_value_any_case() {
        let other = Entry::Reg { key: r"hklm\software\x".into(), name: "DEBUGGER".into(), old: Some(("REG_SZ".into(), "y".into())) };
        assert!(reg(None).same(&other));
        assert!(!reg(None).same(&Entry::Svc { name: "Debugger".into(), mode: "auto".into() }));
    }

    #[test]
    fn service_modes() {
        assert_eq!(svc_mode(Some(2), None), Some("auto"));
        assert_eq!(svc_mode(Some(2), Some(1)), Some("delayed-auto"));
        assert_eq!(svc_mode(Some(4), Some(1)), Some("disabled"));
        assert_eq!(svc_mode(Some(1), None), None);
        assert_eq!(svc_mode(None, None), None);
    }
}
