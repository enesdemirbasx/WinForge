//! Before/after comparison of two snapshots. Only real arithmetic: the delta is `after - before`, the percent is
//! `delta / before * 100` (no percent when `before` is zero or either reading is unavailable), and an action that
//! did not move a metric past its noise threshold is "same", never "improved".
use super::metric::{Metric, Reading, Snapshot, ALL};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    /// The metric moved in its better direction beyond the noise threshold.
    Improved,
    /// It moved in the worse direction beyond the threshold.
    Worse,
    /// It did not move (within the threshold).
    Same,
    /// At least one side could not be measured.
    NotMeasured,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Change {
    pub metric: Metric,
    pub before: Reading,
    pub after: Reading,
    pub verdict: Verdict,
}

impl Change {
    /// after - before; None when either side is unavailable.
    pub fn delta(&self) -> Option<f64> {
        Some(self.after.value()? - self.before.value()?)
    }

    /// Percent change relative to before; None when before is zero or unavailable.
    pub fn pct(&self) -> Option<f64> {
        let b = self.before.value()?;
        if b == 0.0 {
            return None;
        }
        Some((self.after.value()? - b) / b * 100.0)
    }
}

pub fn compare_one(m: Metric, before: Reading, after: Reading) -> Change {
    let verdict = match (before.value(), after.value()) {
        (Some(b), Some(a)) => {
            let d = a - b;
            if d.abs() <= m.epsilon() {
                Verdict::Same
            } else if (d < 0.0) == m.lower_is_better() {
                Verdict::Improved
            } else {
                Verdict::Worse
            }
        }
        _ => Verdict::NotMeasured,
    };
    Change { metric: m, before, after, verdict }
}

pub fn compare(before: &Snapshot, after: &Snapshot) -> Vec<Change> {
    ALL.iter().map(|&m| compare_one(m, before.get(m), after.get(m))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::perf::metric::Reading::{Unavailable, Value};

    fn snap(cpu: Reading, free: Reading) -> Snapshot {
        let mut s = Snapshot::new(1);
        s.set(Metric::IdleCpuPct, cpu);
        s.set(Metric::RamFreeBytes, free);
        s
    }

    #[test]
    fn smaller_is_better_except_free_memory() {
        let c = compare_one(Metric::IdleCpuPct, Value(10.0), Value(4.0));
        assert_eq!((c.verdict, c.delta(), c.pct()), (Verdict::Improved, Some(-6.0), Some(-60.0)));
        let c = compare_one(Metric::IdleCpuPct, Value(4.0), Value(10.0));
        assert_eq!(c.verdict, Verdict::Worse);
        let c = compare_one(Metric::RamFreeBytes, Value(4e9), Value(6e9));
        assert_eq!(c.verdict, Verdict::Improved);
        let c = compare_one(Metric::RamFreeBytes, Value(6e9), Value(4e9));
        assert_eq!(c.verdict, Verdict::Worse);
    }

    #[test]
    fn noise_and_unavailable_are_not_improvements() {
        let c = compare_one(Metric::IdleCpuPct, Value(5.0), Value(4.98));
        assert_eq!(c.verdict, Verdict::Same);
        let c = compare_one(Metric::RamFreeBytes, Value(5e9), Value(5e9 + 500_000.0));
        assert_eq!(c.verdict, Verdict::Same);
        let c = compare_one(Metric::BackgroundProcs, Value(50.0), Value(49.0));
        assert_eq!(c.verdict, Verdict::Improved);
        let c = compare_one(Metric::BootMs, Value(12000.0), Unavailable);
        assert_eq!((c.verdict, c.delta(), c.pct()), (Verdict::NotMeasured, None, None));
    }

    #[test]
    fn percent_is_none_when_before_is_zero() {
        let c = compare_one(Metric::IdleCpuPct, Value(0.0), Value(5.0));
        assert_eq!(c.delta(), Some(5.0));
        assert_eq!(c.pct(), None);
        assert_eq!(c.verdict, Verdict::Worse);
    }

    #[test]
    fn compare_covers_every_metric() {
        let list = compare(&snap(Value(10.0), Value(1e9)), &snap(Value(2.0), Value(3e9)));
        assert_eq!(list.len(), ALL.len());
        assert_eq!(list[0].verdict, Verdict::Improved);
        assert_eq!(list[1].verdict, Verdict::NotMeasured);
    }
}
