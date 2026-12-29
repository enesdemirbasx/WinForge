//! Readings of the performance center (M6/M18): a fixed set of numbers measured from Windows, each either a real
//! value or `Unavailable`. Nothing is estimated: a counter that cannot be read stays unavailable and the UI shows
//! "could not be measured". A snapshot is written as one flat JSON object, so a baseline taken before a change can
//! be read back and compared with the state after it.

/// One measured quantity. Keys are the JSON field names and stay stable across versions.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Metric {
    /// CPU busy share (%) over the sampling window.
    IdleCpuPct,
    /// Used physical memory as a share of total (%).
    RamUsedPct,
    /// Physical memory available, bytes (free + standby, as Windows counts it).
    RamFreeBytes,
    /// Standby page-list bytes.
    StandbyBytes,
    /// Processes without a visible top-level window (system idle / system excluded).
    BackgroundProcs,
    /// Share (%) of the sampling window the system disk was busy (not idle).
    DiskBusyPct,
    /// Duration of the last Windows boot, ms (Diagnostics-Performance event 100; administrator needed).
    BootMs,
    /// CPU package temperature, °C (only when a sensor can be read).
    CpuTempC,
    /// Time a search took, ms (needs the search service with administrator rights).
    SearchMs,
}

pub const ALL: [Metric; 9] = [
    Metric::IdleCpuPct,
    Metric::RamUsedPct,
    Metric::RamFreeBytes,
    Metric::StandbyBytes,
    Metric::BackgroundProcs,
    Metric::DiskBusyPct,
    Metric::BootMs,
    Metric::CpuTempC,
    Metric::SearchMs,
];

impl Metric {
    pub fn key(self) -> &'static str {
        match self {
            Metric::IdleCpuPct => "idle_cpu_pct",
            Metric::RamUsedPct => "ram_used_pct",
            Metric::RamFreeBytes => "ram_free_bytes",
            Metric::StandbyBytes => "standby_bytes",
            Metric::BackgroundProcs => "background_procs",
            Metric::DiskBusyPct => "disk_busy_pct",
            Metric::BootMs => "boot_ms",
            Metric::CpuTempC => "cpu_temp_c",
            Metric::SearchMs => "search_ms",
        }
    }

    pub fn from_key(k: &str) -> Option<Metric> {
        ALL.iter().copied().find(|m| m.key() == k)
    }

    /// Unit of the number; `""` for a count.
    pub fn unit(self) -> &'static str {
        match self {
            Metric::IdleCpuPct | Metric::RamUsedPct | Metric::DiskBusyPct => "%",
            Metric::RamFreeBytes | Metric::StandbyBytes => "B",
            Metric::BackgroundProcs => "",
            Metric::BootMs | Metric::SearchMs => "ms",
            Metric::CpuTempC => "°C",
        }
    }

    /// True when a smaller number is the improvement of this metric.
    pub fn lower_is_better(self) -> bool {
        !matches!(self, Metric::RamFreeBytes)
    }

    /// A change smaller than this is treated as "same" (noise of the counter, not an improvement).
    pub fn epsilon(self) -> f64 {
        match self {
            Metric::RamFreeBytes | Metric::StandbyBytes => 1_048_576.0, // 1 MiB
            Metric::BackgroundProcs => 0.0,
            Metric::CpuTempC => 0.5,
            Metric::BootMs | Metric::SearchMs => 1.0,
            Metric::IdleCpuPct | Metric::RamUsedPct | Metric::DiskBusyPct => 0.05,
        }
    }
}

/// A reading: a real number or "could not be measured".
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Reading {
    Value(f64),
    Unavailable,
}

impl Reading {
    pub fn value(self) -> Option<f64> {
        match self {
            Reading::Value(v) if v.is_finite() => Some(v),
            _ => None,
        }
    }
    pub fn is_available(self) -> bool {
        self.value().is_some()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    /// Unix time in seconds when the snapshot was taken.
    pub ts: u64,
    /// One entry per metric, in `ALL` order.
    pub items: Vec<(Metric, Reading)>,
}

impl Snapshot {
    pub fn new(ts: u64) -> Snapshot {
        Snapshot { ts, items: ALL.iter().map(|&m| (m, Reading::Unavailable)).collect() }
    }

    pub fn get(&self, m: Metric) -> Reading {
        self.items.iter().find(|(k, _)| *k == m).map(|(_, r)| *r).unwrap_or(Reading::Unavailable)
    }

    pub fn set(&mut self, m: Metric, r: Reading) {
        match self.items.iter_mut().find(|(k, _)| *k == m) {
            Some((_, slot)) => *slot = r,
            None => self.items.push((m, r)),
        }
    }

    /// One flat JSON object: `{"ts":1740000000,"idle_cpu_pct":3.5,...,"cpu_temp_c":null}`.
    pub fn encode(&self) -> String {
        let mut out = format!("{{\"ts\":{}", self.ts);
        for &(m, r) in &self.items {
            out.push_str(&format!(",\"{}\":", m.key()));
            match r.value() {
                Some(v) => out.push_str(&format!("{v}")),
                None => out.push_str("null"),
            }
        }
        out.push('}');
        out
    }

    /// Reads a snapshot back; None when the text is not a snapshot object or has no `ts`.
    pub fn decode(text: &str) -> Option<Snapshot> {
        let ts = ts_field(text)? as u64;
        let mut snap = Snapshot::new(ts);
        for m in ALL {
            let Some(token) = value_after(text, m.key()) else { continue };
            if token == "null" {
                continue; // stays Unavailable
            }
            if let Ok(v) = token.parse::<f64>() {
                snap.set(m, Reading::Value(v));
            }
        }
        Some(snap)
    }
}

/// The token after `"key"`, skipping spaces around the colon; None when the key is missing.
fn value_after<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"");
    let pos = text.find(&needle)? + needle.len();
    let rest = text[pos..].trim_start().strip_prefix(':')?.trim_start();
    let end = rest.find([',', '}', ' ', '\n', '\r', '\t']).unwrap_or(rest.len());
    Some(&rest[..end])
}

fn ts_field(text: &str) -> Option<f64> {
    value_after(text, "ts")?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_round_trip_and_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for m in ALL {
            assert!(seen.insert(m.key()), "duplicate key {}", m.key());
            assert_eq!(Metric::from_key(m.key()), Some(m));
        }
        assert_eq!(Metric::from_key("nope"), None);
    }

    #[test]
    fn encode_decode_round_trip_keeps_unavailable() {
        let mut s = Snapshot::new(1740000000);
        s.set(Metric::IdleCpuPct, Reading::Value(3.25));
        s.set(Metric::RamFreeBytes, Reading::Value(8_589_934_592.0));
        s.set(Metric::CpuTempC, Reading::Value(f64::NAN));
        let text = s.encode();
        assert!(text.contains("\"cpu_temp_c\":null"));
        let back = Snapshot::decode(&text).unwrap();
        assert_eq!(back.ts, s.ts);
        assert_eq!(back.get(Metric::IdleCpuPct).value(), Some(3.25));
        assert_eq!(back.get(Metric::RamFreeBytes).value(), Some(8_589_934_592.0));
        assert!(!back.get(Metric::CpuTempC).is_available(), "NaN is written as null, so it reads back unavailable");
        assert!(!back.get(Metric::SearchMs).is_available());
    }

    #[test]
    fn decode_rejects_garbage_and_reads_spaces() {
        assert!(Snapshot::decode("hello").is_none());
        assert!(Snapshot::decode("{}").is_none());
        let s = Snapshot::decode("{ \"ts\" : 42 , \"boot_ms\" : 12345 }").unwrap();
        assert_eq!(s.ts, 42);
        assert_eq!(s.get(Metric::BootMs).value(), Some(12345.0));
        assert_eq!(s.items.len(), ALL.len());
    }
}
