//! Transactions: the changes one run makes under a single id, and rolling them back without overwriting what the
//! user changed afterwards. Pure logic; a test target, `std` + `winrust-common`.

use winrust_common::journal::Entry;

/// What a run wrote for one value or service; compared with the current state before a rollback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Applied {
    /// Registry value: (type, data); None = the value was removed.
    Reg(Option<(String, String)>),
    /// Service start mode (`auto`, `delayed-auto`, `demand`, `disabled`).
    Svc(String),
}

/// One change of a transaction: the old value to restore and what was written in its place.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub entry: Entry,
    pub applied: Applied,
}

/// A transaction: its id, when it started and which components it touched.
#[derive(Debug, Clone, PartialEq)]
pub struct Tx {
    pub id: String,
    pub ts: u64,
    pub components: Vec<String>,
    pub changes: Vec<Change>,
}

/// What became of one change during a rollback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The value still held what the run wrote: the old value is back.
    Restored,
    /// The value already held the old value: nothing had to be done.
    Unchanged,
    /// Someone else changed the value after the run: left alone, with the value found now.
    Skipped(Applied),
    /// Reading the current value or restoring the old one failed.
    Failed(String),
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

/// Name of the value or service a change touches, for a warning line.
pub fn label(e: &Entry) -> String {
    match e {
        Entry::Reg { key, name, .. } => format!(r"{key}\{name}"),
        Entry::Svc { name, .. } => name.clone(),
    }
}

impl Tx {
    pub fn new(id: impl Into<String>, ts: u64) -> Tx {
        Tx { id: id.into(), ts, components: Vec::new(), changes: Vec::new() }
    }

    pub fn touch(&mut self, component: &str) {
        if !self.components.iter().any(|c| c.eq_ignore_ascii_case(component)) {
            self.components.push(component.to_string());
        }
    }

    pub fn record(&mut self, entry: Entry, applied: Applied) {
        self.changes.push(Change { entry, applied });
    }

    /// Rolled back, newest change first. A value that no longer holds what the run wrote (changed by the user or
    /// another program since) is left alone and reported as `Skipped`, never overwritten.
    pub fn rollback(
        &self,
        mut current: impl FnMut(&Entry) -> Result<Applied, String>,
        mut restore: impl FnMut(&Entry) -> Result<(), String>,
    ) -> Vec<Outcome> {
        self.changes
            .iter()
            .rev()
            .map(|c| {
                let now = match current(&c.entry) {
                    Ok(v) => v,
                    Err(e) => return Outcome::Failed(e),
                };
                if same(&now, &c.applied) {
                    match restore(&c.entry) {
                        Ok(()) => Outcome::Restored,
                        Err(e) => Outcome::Failed(e),
                    }
                } else if same(&now, &old_state(&c.entry)) {
                    Outcome::Unchanged
                } else {
                    Outcome::Skipped(now)
                }
            })
            .collect()
    }
}

/// Changes that were not put back (restore failed or the value had been changed by someone else).
pub fn left_alone(outcomes: &[Outcome]) -> usize {
    outcomes.iter().filter(|o| matches!(o, Outcome::Skipped(_) | Outcome::Failed(_))).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reg(key: &str, name: &str, old: Option<(&str, &str)>) -> Entry {
        Entry::Reg { key: key.into(), name: name.into(), old: old.map(|(t, d)| (t.into(), d.into())) }
    }

    fn svc(name: &str, mode: &str) -> Entry {
        Entry::Svc { name: name.into(), mode: mode.into() }
    }

    #[test]
    fn same_compares_types_and_modes_without_case_and_data_exactly() {
        assert!(same(&Applied::Reg(None), &Applied::Reg(None)));
        assert!(same(&Applied::Reg(Some(("reg_sz".into(), "a".into()))), &Applied::Reg(Some(("REG_SZ".into(), "a".into())))));
        assert!(!same(&Applied::Reg(Some(("REG_SZ".into(), "a".into()))), &Applied::Reg(Some(("REG_SZ".into(), "b".into())))));
        assert!(!same(&Applied::Reg(None), &Applied::Reg(Some(("REG_SZ".into(), String::new())))));
        assert!(same(&Applied::Svc("Delayed-Auto".into()), &Applied::Svc("delayed-auto".into())));
        assert!(!same(&Applied::Svc("auto".into()), &Applied::Svc("demand".into())));
        assert!(!same(&Applied::Reg(None), &Applied::Svc("auto".into())));
    }

    #[test]
    fn rollback_restores_newest_first_when_values_are_ours() {
        let mut tx = Tx::new("t-1", 100);
        tx.touch("topbar");
        tx.touch("TOPBAR");
        tx.record(reg(r"HKLM\SOFTWARE\X", "A", None), Applied::Reg(Some(("REG_DWORD".into(), "1".into()))));
        tx.record(svc("WSearch", "delayed-auto"), Applied::Svc("disabled".into()));
        assert_eq!(tx.components, vec!["topbar"]);
        let mut order = Vec::new();
        let outcomes = tx.rollback(
            |e| match e {
                Entry::Reg { key, name, .. } => {
                    let _ = (key, name);
                    Ok(Applied::Reg(Some(("REG_DWORD".into(), "1".into()))))
                }
                Entry::Svc { .. } => Ok(Applied::Svc("disabled".into())),
            },
            |e| {
                order.push(label(e));
                Ok(())
            },
        );
        assert_eq!(outcomes, vec![Outcome::Restored, Outcome::Restored]);
        assert_eq!(order, vec!["WSearch", r"HKLM\SOFTWARE\X\A"]);
        assert_eq!(left_alone(&outcomes), 0);
    }

    #[test]
    fn rollback_skips_a_value_the_user_changed_and_leaves_it_alone() {
        let mut tx = Tx::new("t-2", 100);
        tx.record(reg(r"HKLM\SOFTWARE\X", "Debugger", Some(("REG_SZ", "old.exe"))), Applied::Reg(Some(("REG_SZ".into(), "ours.exe".into()))));
        // the value we wrote was created from nothing and the user has since deleted it: already the old state
        tx.record(reg(r"HKLM\SOFTWARE\X", "Gone", None), Applied::Reg(Some(("REG_SZ".into(), "ours.exe".into()))));
        let restored = std::cell::Cell::new(0);
        let outcomes = tx.rollback(
            |e| match e {
                Entry::Reg { name, .. } if name == "Debugger" => Ok(Applied::Reg(Some(("REG_SZ".into(), "user.exe".into())))),
                _ => Ok(Applied::Reg(None)),
            },
            |_| {
                restored.set(restored.get() + 1);
                Ok(())
            },
        );
        // newest first: "Gone" is gone already (nothing to do), "Debugger" was changed by the user
        assert_eq!(outcomes, vec![Outcome::Unchanged, Outcome::Skipped(Applied::Reg(Some(("REG_SZ".into(), "user.exe".into()))))]);
        assert_eq!(restored.get(), 0);
        assert_eq!(left_alone(&outcomes), 1);
    }

    #[test]
    fn rollback_reports_read_and_restore_failures_without_touching_the_value() {
        let mut tx = Tx::new("t-3", 100);
        tx.record(svc("A", "auto"), Applied::Svc("disabled".into()));
        tx.record(svc("B", "demand"), Applied::Svc("disabled".into()));
        let outcomes = tx.rollback(
            |e| match e {
                Entry::Svc { name, .. } if name == "A" => Err("access denied".into()),
                _ => Ok(Applied::Svc("disabled".into())),
            },
            |e| match e {
                Entry::Svc { name, .. } if name == "B" => Err("sc failed".into()),
                _ => panic!("restore must not be tried for a value that could not be read"),
            },
        );
        // newest first: B restore fails, A read fails
        assert_eq!(outcomes, vec![Outcome::Failed("sc failed".into()), Outcome::Failed("access denied".into())]);
        assert_eq!(left_alone(&outcomes), 2);
    }

    #[test]
    fn old_state_matches_the_journal_entry() {
        assert_eq!(old_state(&reg("K", "N", None)), Applied::Reg(None));
        assert_eq!(old_state(&reg("K", "N", Some(("REG_DWORD", "2")))), Applied::Reg(Some(("REG_DWORD".into(), "2".into()))));
        assert_eq!(old_state(&svc("S", "auto")), Applied::Svc("auto".into()));
        assert!(same(&old_state(&svc("S", "Auto")), &Applied::Svc("auto".into())));
    }
}
