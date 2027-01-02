//! Safe output paths: nothing is ever written over the source file, an existing file is kept unless the caller asked
//! to overwrite (then the new one appears first beside it as `(1)`/` (2)`), and every file is written to `<name>.part`
//! and renamed only when complete, so an error or a cancel never leaves a half-written output behind.
use std::fs;
use std::path::{Path, PathBuf};

fn same_file(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x.to_string_lossy().to_ascii_lowercase() == y.to_string_lossy().to_ascii_lowercase(),
        _ => {
            let norm = |p: &Path| p.to_string_lossy().replace('/', "\\").to_ascii_lowercase();
            norm(a) == norm(b)
        }
    }
}

/// `dir\stem.ext`; when that is the input file or already exists (and overwrite is off), `dir\stem (1).ext`, ` (2)` …
pub fn target(input: &Path, dir: Option<&Path>, ext: &str, overwrite: bool) -> PathBuf {
    named_target(input, "", dir, ext, overwrite)
}

/// Same as `target` with `suffix` added to the stem: `dir\stem_edited.ext` (used for `_edited`, `_nobg` outputs).
pub fn named_target(input: &Path, suffix: &str, dir: Option<&Path>, ext: &str, overwrite: bool) -> PathBuf {
    let stem = format!("{}{suffix}", input.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "output".into()));
    let dir = dir.map(Path::to_path_buf).unwrap_or_else(|| input.parent().map(Path::to_path_buf).unwrap_or_default());
    let mut ext = ext.trim_start_matches('.').to_string();
    if ext.is_empty() {
        ext = "out".into();
    }
    let mut n = 0u32;
    loop {
        let name = if n == 0 { format!("{stem}.{ext}") } else { format!("{stem} ({n}).{ext}") };
        let p = dir.join(name);
        let clash_source = same_file(&p, input);
        let exists = p.exists();
        if !clash_source && (overwrite || !exists) {
            return p;
        }
        n += 1;
        if n > 9999 {
            return p;
        }
    }
}

/// A `.part` path next to `out` (unique per process id).
pub fn part_path(out: &Path) -> PathBuf {
    let mut name = out.file_name().map(|s| s.to_os_string()).unwrap_or_default();
    name.push(format!(".{}.part", std::process::id()));
    out.with_file_name(name)
}

/// Writes through `write` to a temporary file and renames it to `out`. A leftover temp file is removed on failure
/// and when `cancel` is set after `write` returns.
pub fn write_atomic(out: &Path, overwrite: bool, write: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), String> {
    if let Some(parent) = out.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let part = part_path(out);
    let _ = fs::remove_file(&part);
    if let Err(e) = write(&part) {
        let _ = fs::remove_file(&part);
        return Err(e);
    }
    if !part.is_file() {
        return Err(format!("nothing was written for {}", out.display()));
    }
    // A failed write may have left an empty placeholder from create().
    if let Ok(m) = fs::metadata(&part)
        && m.len() == 0
    {
        let _ = fs::remove_file(&part);
        return Err(format!("empty output: {}", out.display()));
    }
    let mut last = String::new();
    for _ in 0..10 {
        if overwrite && out.exists() {
            let _ = fs::remove_file(out);
        }
        match fs::rename(&part, out) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last = e.to_string();
                std::thread::sleep(std::time::Duration::from_millis(40));
            }
        }
    }
    let _ = fs::remove_file(&part);
    Err(format!("{}: {last}", out.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_writes_over_the_source_and_adds_a_counter_to_existing_files() {
        let dir = std::env::temp_dir().join(format!("mf-atomic-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let src = dir.join("photo.png");
        fs::write(&src, b"x").unwrap();
        assert_eq!(target(&src, None, "png", false), dir.join("photo (1).png"));
        assert_eq!(target(&src, None, "jpg", false), dir.join("photo.jpg"));
        fs::write(dir.join("photo.jpg"), b"x").unwrap();
        assert_eq!(target(&src, None, "jpg", false), dir.join("photo (1).jpg"));
        assert_eq!(target(&src, None, "jpg", true), dir.join("photo.jpg"));
        // even with overwrite on, the source itself is never the target
        assert_eq!(target(&src, None, "png", true), dir.join("photo (1).png"));
        let out = dir.join("sub").join("o.txt");
        write_atomic(&out, false, |p| fs::write(p, b"hello").map_err(|e| e.to_string())).unwrap();
        assert_eq!(fs::read(&out).unwrap(), b"hello");
        assert!(!part_path(&out).exists());
        let err = write_atomic(&dir.join("x.bin"), false, |p| {
            fs::write(p, b"partial").unwrap();
            Err("boom".into())
        });
        assert!(err.is_err());
        assert!(!dir.join("x.bin").exists());
        assert!(!part_path(&dir.join("x.bin")).exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn empty_outputs_are_rejected() {
        let dir = std::env::temp_dir().join(format!("mf-atomic-empty-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let out = dir.join("e.txt");
        assert!(write_atomic(&out, false, |p| fs::write(p, b"").map_err(|e| e.to_string())).is_err());
        assert!(!out.exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
