//! Real readings for `Snapshot` from Windows counters. Every counter that cannot be read here (no right, no
//! device, no such API) stays `Unavailable`: nothing is guessed.
use super::metric::{Metric, Reading, Snapshot};
use std::collections::HashSet;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, INVALID_HANDLE_VALUE, LPARAM};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS};
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::GetSystemTimes;
use windows_sys::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindow, GetWindowThreadProcessId, IsWindowVisible, GW_OWNER};

const IOCTL_DISK_PERFORMANCE: u32 = 0x0007_0020;

fn now_ts() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Takes every reading. CPU and disk are sampled over the same `window` (sleep once); the rest is read at once.
pub fn take(window: Duration) -> Snapshot {
    let mut snap = Snapshot::new(now_ts());
    let cpu0 = cpu_times();
    let disk0 = disk_sample();
    let t0 = Instant::now();
    std::thread::sleep(window);
    let elapsed = t0.elapsed();
    let cpu1 = cpu_times();
    if let (Some(a), Some(b)) = (cpu0, cpu1) {
        snap.set(Metric::IdleCpuPct, Reading::Value(cpu_pct(a, b)));
    }
    if let (Some(i0), Some(i1)) = (disk0, disk_sample())
        && let Some(pct) = disk_busy_pct(i1.saturating_sub(i0), elapsed)
    {
        snap.set(Metric::DiskBusyPct, Reading::Value(pct));
    }
    let (used_pct, avail) = memory();
    if let Some(p) = used_pct {
        snap.set(Metric::RamUsedPct, Reading::Value(p));
    }
    if let Some(a) = avail {
        snap.set(Metric::RamFreeBytes, Reading::Value(a as f64));
    }
    if let Some(l) = crate::mem::lists() {
        snap.set(Metric::StandbyBytes, Reading::Value(l.standby as f64));
    }
    snap.set(Metric::BackgroundProcs, Reading::Value(background_procs() as f64));
    if let Some(ms) = latest_boot_ms() {
        snap.set(Metric::BootMs, Reading::Value(ms));
    }
    // CpuTempC and SearchMs stay Unavailable: no universal temperature sensor API, and search timing needs the
    // search service with administrator rights (it is measured by the search tests, not guessed here).
    snap
}

// ---------- CPU ----------
fn cpu_times() -> Option<(u64, u64, u64)> {
    let (mut idle, mut kernel, mut user) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
    let ok = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } != 0;
    let ft = |f: FILETIME| ((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64;
    ok.then(|| (ft(idle), ft(kernel), ft(user)))
}

/// Busy share (%) between two GetSystemTimes samples; kernel time includes idle.
pub fn cpu_pct(a: (u64, u64, u64), b: (u64, u64, u64)) -> f64 {
    let (i0, k0, u0) = a;
    let (i1, k1, u1) = b;
    let idle = i1.saturating_sub(i0);
    let total = k1.saturating_sub(k0) + u1.saturating_sub(u0);
    if total == 0 {
        return 0.0;
    }
    ((total.saturating_sub(idle)) as f64 / total as f64 * 100.0).clamp(0.0, 100.0)
}

// ---------- RAM ----------
fn memory() -> (Option<f64>, Option<u64>) {
    let mut m = MEMORYSTATUSEX { dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32, ..unsafe { std::mem::zeroed() } };
    if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 || m.ullTotalPhys == 0 {
        return (None, None);
    }
    let used = m.ullTotalPhys.saturating_sub(m.ullAvailPhys) as f64 / m.ullTotalPhys as f64 * 100.0;
    (Some(used), Some(m.ullAvailPhys))
}

// ---------- background processes ----------
fn process_ids() -> Vec<u32> {
    let mut out = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return out;
        }
        let mut pe: PROCESSENTRY32W = std::mem::zeroed();
        pe.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut pe) != 0 {
            loop {
                out.push(pe.th32ProcessID);
                if Process32NextW(snap, &mut pe) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    out
}

unsafe extern "system" fn collect_visible(hwnd: *mut std::ffi::c_void, lparam: LPARAM) -> i32 {
    unsafe {
        let set = &mut *(lparam as *mut HashSet<u32>);
        if IsWindowVisible(hwnd) != 0 && GetWindow(hwnd, GW_OWNER).is_null() {
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid != 0 {
                set.insert(pid);
            }
        }
    }
    1
}

fn visible_pids() -> HashSet<u32> {
    let mut set = HashSet::new();
    unsafe { EnumWindows(Some(collect_visible), &mut set as *mut HashSet<u32> as LPARAM) };
    set
}

/// Processes without a visible top-level window; PID 0 (idle), 4 (System) and `skip` are left out.
pub fn background_count(pids: &[u32], visible: &HashSet<u32>, skip: &[u32]) -> usize {
    pids.iter().filter(|p| **p != 0 && **p != 4 && !skip.contains(p) && !visible.contains(p)).count()
}

fn background_procs() -> usize {
    let me = std::process::id();
    background_count(&process_ids(), &visible_pids(), &[me])
}

// ---------- disk ----------
/// Opens the system physical drive and asks IOCTL_DISK_PERFORMANCE for its idle time (100 ns ticks).
/// None when the handle cannot be opened or the driver does not answer (no right, unusual device).
fn disk_sample() -> Option<u64> {
    let path: Vec<u16> = r"\\.\PhysicalDrive0".encode_utf16().chain([0]).collect();
    unsafe {
        let h: HANDLE = windows_sys::Win32::Storage::FileSystem::CreateFileW(
            path.as_ptr(),
            windows_sys::Win32::Foundation::GENERIC_READ,
            windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ | windows_sys::Win32::Storage::FileSystem::FILE_SHARE_WRITE,
            std::ptr::null(),
            windows_sys::Win32::Storage::FileSystem::OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        );
        if h == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut buf = [0u8; 128];
        let mut ret = 0u32;
        let ok = DeviceIoControl(h, IOCTL_DISK_PERFORMANCE, std::ptr::null(), 0, buf.as_mut_ptr().cast(), buf.len() as u32, &mut ret, std::ptr::null_mut()) != 0;
        CloseHandle(h);
        (ok && ret as usize >= 40).then(|| u64::from_le_bytes(buf[32..40].try_into().unwrap()))
    }
}

/// Busy share (%) of the disk: everything in the window that was not idle. `idle_delta` is in 100 ns ticks.
pub fn disk_busy_pct(idle_delta: u64, elapsed: Duration) -> Option<f64> {
    let span = elapsed.as_nanos() / 100;
    if span == 0 {
        return None;
    }
    let idle = idle_delta.min(span as u64) as f64;
    Some(((span as f64 - idle) / span as f64 * 100.0).clamp(0.0, 100.0))
}

// ---------- boot time ----------
fn latest_boot_ms() -> Option<f64> {
    let xml = events_xml("Microsoft-Windows-Diagnostics-Performance/Operational", "*[System[EventID=100]]", 1);
    parse_boot_time(&xml)
}

/// `<Data Name='BootTime'>12345</Data>` of the newest boot event; None when the channel is unreadable or empty.
pub fn parse_boot_time(xml: &str) -> Option<f64> {
    let ev = xml.split("<Event ").nth(1)?;
    let key = "<Data Name='BootTime'>";
    let rest = &ev[ev.find(key)? + key.len()..];
    rest[..rest.find("</Data>")?].trim().parse::<f64>().ok()
}

fn events_xml(channel: &str, query: &str, max: usize) -> String {
    use windows_sys::Win32::System::EventLog::*;
    let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let mut out = String::new();
    unsafe {
        let q = EvtQuery(0, w(channel).as_ptr(), w(query).as_ptr(), EvtQueryChannelPath | EvtQueryReverseDirection);
        if q == 0 {
            return out;
        }
        let mut buf: Vec<u16> = vec![0; 8192];
        let mut evs = [0isize; 8];
        let mut n = 0u32;
        if EvtNext(q, (max.min(evs.len())) as u32, evs.as_mut_ptr(), 2000, 0, &mut n) != 0 {
            for &e in &evs[..n as usize] {
                let (mut used, mut props) = (0u32, 0u32);
                if EvtRender(0, e, EvtRenderEventXml, (buf.len() * 2) as u32, buf.as_mut_ptr().cast(), &mut used, &mut props) == 0 {
                    buf.resize(used as usize / 2 + 1, 0);
                    if EvtRender(0, e, EvtRenderEventXml, (buf.len() * 2) as u32, buf.as_mut_ptr().cast(), &mut used, &mut props) == 0 {
                        used = 0;
                    }
                }
                let len = (used as usize / 2).saturating_sub(1);
                out.push_str(&String::from_utf16_lossy(&buf[..len]));
                EvtClose(e);
            }
        }
        EvtClose(q);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_count_skips_system_idle_self_and_visible() {
        let visible: HashSet<u32> = [10u32, 20].into_iter().collect();
        let pids = [0u32, 4, 10, 20, 30, 40, 50];
        assert_eq!(background_count(&pids, &visible, &[50]), 2); // 30 and 40
        assert_eq!(background_count(&[], &visible, &[]), 0);
    }

    #[test]
    fn cpu_pct_is_busy_over_total() {
        assert_eq!(cpu_pct((100, 200, 100), (150, 250, 150)), 50.0); // idle +50 inside kernel +50, user +50 -> 50/100
        assert_eq!(cpu_pct((1, 1, 1), (1, 1, 1)), 0.0);
        assert!((cpu_pct((0, 0, 0), (0, 100, 0)) - 100.0).abs() < 1e-9);
    }

    #[test]
    fn disk_busy_is_what_was_not_idle() {
        let d = Duration::from_millis(100); // 1_000_000 ticks
        assert_eq!(disk_busy_pct(0, d), Some(100.0));
        assert_eq!(disk_busy_pct(1_000_000, d), Some(0.0));
        assert_eq!(disk_busy_pct(750_000, d), Some(25.0));
        assert_eq!(disk_busy_pct(9_000_000, d), Some(0.0)); // clamped
        assert_eq!(disk_busy_pct(0, Duration::ZERO), None);
    }

    #[test]
    fn boot_time_is_parsed_from_event_xml() {
        let xml = "<Event xmlns='x'><System><EventID>100</EventID></System><EventData><Data Name='BootTime'>14321</Data><Data Name='MainPathBootTime'>9000</Data></EventData></Event>";
        assert_eq!(parse_boot_time(xml), Some(14321.0));
        assert_eq!(parse_boot_time("<Event><System/></Event>"), None);
        assert_eq!(parse_boot_time(""), None);
    }

    #[test]
    fn take_reads_real_ram_and_counts_itself_as_foreground_or_background() {
        let s = take(Duration::from_millis(120));
        assert!(s.ts > 1_600_000_000);
        let used = s.get(Metric::RamUsedPct).value().unwrap();
        assert!((0.0..=100.0).contains(&used));
        assert!(s.get(Metric::RamFreeBytes).value().unwrap() > 0.0);
        assert!(s.get(Metric::BackgroundProcs).value().unwrap() >= 1.0);
        assert!(s.get(Metric::IdleCpuPct).value().is_some());
    }
}
