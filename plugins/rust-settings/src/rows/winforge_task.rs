//! Reads whether a scheduled task is registered, through the Task Scheduler COM API (ITaskService):
//! no schtasks.exe or PowerShell child, and no file under System32\Tasks (not readable without elevation).

use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx};
use windows::Win32::System::TaskScheduler::{ITaskService, TaskScheduler};
use windows::Win32::System::Variant::VARIANT;
use windows::core::BSTR;

const ACCESS_DENIED: u32 = 0x8007_0005;

/// True when registered, false when the task does not exist, None when the query itself failed (unknown):
/// callers keep showing the stored preference instead of flipping the switch off on a transient error.
pub(crate) fn watch_task_registered() -> Option<bool> {
    task_registered("WinForge-update")
}

fn task_registered(name: &str) -> Option<bool> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); // already initialized on this thread is fine
        let s: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER).ok()?;
        let v = VARIANT::default();
        s.Connect(&v, &v, &v, &v).ok()?;
        let root = s.GetFolder(&BSTR::from("\\")).ok()?;
        match root.GetTask(&BSTR::from(name)) {
            Ok(_) => Some(true),
            Err(e) => {
                let code = e.code().0 as u32;
                if matches!(code, 0x8007_0002 | 0x8007_0003) {
                    return Some(false);
                }
                // A leftover file with a locked-down ACL answers GetTask with access denied; the task list
                // only holds tasks the scheduler can actually run, so look the name up there instead.
                if code == ACCESS_DENIED {
                    return listed_in_root(&root, name);
                }
                None
            }
        }
    }
}

/// Whether `name` appears among the tasks of the root folder; None when the list itself cannot be read.
fn listed_in_root(root: &windows::Win32::System::TaskScheduler::ITaskFolder, name: &str) -> Option<bool> {
    unsafe {
        let tasks = root.GetTasks(0).ok()?;
        let n = tasks.Count().ok()?;
        for i in 1..=n {
            if let Ok(t) = tasks.get_Item(&VARIANT::from(i)) {
                if let Ok(nm) = t.Name() {
                    if same_name(&nm.to_string(), name) {
                        return Some(true);
                    }
                }
            }
        }
        Some(false)
    }
}

fn same_name(found: &str, want: &str) -> bool {
    found.eq_ignore_ascii_case(want)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_task_that_does_not_exist_reads_as_missing() {
        assert_eq!(task_registered("WinForge-zz-no-such-task-77a1"), Some(false));
    }

    #[test]
    fn task_names_match_without_regard_to_case() {
        assert!(same_name("WinForge-update", "WinForge-update"));
        assert!(same_name("winforge-UPDATE", "WinForge-update"));
        assert!(!same_name("WinForge-update2", "WinForge-update"));
    }
}
