//! Release version tokens: numeric `v1.2.3` and pre-release `v1.2.3-dev.2` (the developer channel).
use std::cmp::Ordering;

/// A release version with an optional pre-release suffix. Numeric parts compare as numbers; a pre-release is lower than
/// its own final release (`v0.9.3-dev.2 < v0.9.3`), and two pre-releases compare part by part (numbers as numbers, text
/// case-insensitively). A leading `v` or `V` is optional. Strict: no spaces, signs, quotes or trailing arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelVer {
    pub nums: Vec<u64>,
    pub pre: Option<String>,
}

impl RelVer {
    pub fn parse(s: &str) -> Option<Self> {
        let rest = s.strip_prefix(['v', 'V']).unwrap_or(s);
        let (nums, pre) = match rest.split_once('-') {
            Some((n, p)) => (n, Some(p)),
            None => (rest, None),
        };
        if nums.is_empty() || nums.split('.').any(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit())) {
            return None;
        }
        let nums = nums.split('.').map(|p| p.parse::<u64>().ok()).collect::<Option<Vec<u64>>>()?;
        let Some(p) = pre else { return Some(Self { nums, pre: None }) };
        let valid = !p.is_empty() && p.len() <= 40 && p.split('.').all(|id| !id.is_empty() && id.len() <= 20 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
        valid.then(|| Self { nums, pre: Some(p.to_ascii_lowercase()) })
    }

    /// `v0.9.3-dev.2` is a pre-release; `v0.9.3` is not.
    pub fn is_pre(&self) -> bool {
        self.pre.is_some()
    }
}

/// A numeric identifier is lower than a text one (semver); digit strings compare by value without overflowing.
fn part_cmp(a: &str, b: &str) -> Ordering {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());
    match (digits(a), digits(b)) {
        (true, true) => {
            let (a, b) = (a.trim_start_matches('0'), b.trim_start_matches('0'));
            a.len().cmp(&b.len()).then_with(|| a.cmp(b))
        }
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => a.cmp(b),
    }
}

fn pre_cmp(a: &str, b: &str) -> Ordering {
    let mut x = a.split('.');
    let mut y = b.split('.');
    loop {
        match (x.next(), y.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less, // fewer fields is lower (`dev` < `dev.1`)
            (Some(_), None) => return Ordering::Greater,
            (Some(p), Some(q)) => match part_cmp(p, q) {
                Ordering::Equal => continue,
                o => return o,
            },
        }
    }
}

impl Ord for RelVer {
    fn cmp(&self, o: &Self) -> Ordering {
        self.nums.cmp(&o.nums).then_with(|| match (&self.pre, &o.pre) {
            (None, None) => Ordering::Equal,
            (None, Some(_)) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
            (Some(a), Some(b)) => pre_cmp(a, b),
        })
    }
}

impl PartialOrd for RelVer {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pre_releases_sort_below_their_final_release() {
        let v = |s: &str| RelVer::parse(s).unwrap();
        assert!(v("v0.9.3-dev.2") > v("v0.9.2"));
        assert!(v("v0.9.3") > v("v0.9.3-dev.2"));
        assert!(v("v0.9.3-dev.10") > v("v0.9.3-dev.2"));
        assert!(v("v0.9.3-rc.1") > v("v0.9.3-dev.9"));
        assert!(v("v0.9.3-dev.1.1") > v("v0.9.3-dev.1"));
        assert_eq!(v("v0.9.3-DEV.2"), v("v0.9.3-dev.2"));
        assert!(v("v0.10.0") > v("v0.9.9"));
        assert!(v("0.9.3") == v("v0.9.3"));
        assert!(v("v0.9.3-dev.2").is_pre());
        assert!(!v("v0.9.3").is_pre());
    }

    #[test]
    fn malformed_versions_are_refused() {
        for bad in ["", "v", "0.5.4-", "v1.x", "v1..2", "v1.2 ", " v1.2", "v1.2-dev 3", "v1.2-ü", "1.2\n"] {
            assert_eq!(RelVer::parse(bad), None, "{bad:?}");
        }
    }
}
