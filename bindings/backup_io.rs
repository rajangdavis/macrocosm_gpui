#![allow(dead_code)]
//! File-system backup & preset-pack I/O effects for `bindings/backup_io.rb`
//! (`rust_file "backup_io.rs", as: :backup_io_rt`).
//!
//! Uses only `std` (zero extra crates). Timestamped backups live in the same app data folder as
//! `state.json` (`<data_dir>/macrocosm/backups/`), and `list_backups` also discovers bundled/local
//! `backups/*.json` packs (such as `backups/captured-macrocosm.json`).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn app_backups_dir() -> PathBuf {
    let base = if let Some(d) = std::env::var_os("GPUI_DSL_DATA_DIR") {
        PathBuf::from(d)
    } else if cfg!(target_os = "macos") {
        home_dir().join("Library/Application Support")
    } else if cfg!(windows) {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(home_dir)
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home_dir().join(".local/share"))
    };
    base.join("macrocosm").join("backups")
}

fn expand_tilde(path: &str) -> PathBuf {
    let trimmed = path.trim();
    if let Some(rest) = trimmed.strip_prefix("~/") {
        home_dir().join(rest)
    } else if trimmed == "~" {
        home_dir()
    } else {
        PathBuf::from(trimmed)
    }
}

/// Format current UTC time as `YYYYMMDD-HHMMSS` (Howard Hinnant's civil-from-days algorithm).
fn utc_stamp() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = rem / 3_600;
    let min = (rem % 3_600) / 60;
    let sec = rem % 60;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    format!("{year:04}{m:02}{d:02}-{hour:02}{min:02}{sec:02}")
}

/// Write a timestamped `macrocosm-YYYYMMDD-HHMMSS.json` backup into the app's backups folder.
pub fn write_backup(json: &str) -> String {
    let dir = app_backups_dir();
    if let Err(e) = fs::create_dir_all(&dir) {
        return format!("error: cannot create backup folder {}: {e}", dir.display());
    }
    let path = dir.join(format!("macrocosm-{}.json", utc_stamp()));
    match fs::write(&path, json) {
        Ok(()) => format!("Saved backup: {}", path.display()),
        Err(e) => format!("error: cannot write backup {}: {e}", path.display()),
    }
}

fn collect_json_files(dir: &Path, out: &mut Vec<String>, seen: &mut BTreeSet<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut entries: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("json"))
        })
        .collect();
    entries.sort();
    entries.reverse();
    for p in entries {
        let canon = fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
        if seen.insert(canon) {
            out.push(p.to_string_lossy().to_string());
        }
    }
}

/// List available `.json` backups from the app's backups folder and any local `backups/` directory.
pub fn list_backups() -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    collect_json_files(&app_backups_dir(), &mut out, &mut seen);
    collect_json_files(Path::new("backups"), &mut out, &mut seen);
    collect_json_files(Path::new("macrocosm_gpui/backups"), &mut out, &mut seen);
    out
}

fn resolve_read_path(raw: &str) -> PathBuf {
    let p = expand_tilde(raw);
    if p.exists() {
        return p;
    }
    for base in [
        app_backups_dir(),
        PathBuf::from("backups"),
        PathBuf::from("macrocosm_gpui/backups"),
    ] {
        let candidate = base.join(raw.trim());
        if candidate.exists() {
            return candidate;
        }
    }
    p
}

/// Read a backup or preset-pack file from disk (accepts full paths, `~/...`, or a filename in `backups/`).
pub fn read_file(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return "error: enter or select a backup file path first".to_string();
    }
    let resolved = resolve_read_path(trimmed);
    match fs::read_to_string(&resolved) {
        Ok(text) => text,
        Err(e) => format!("error: cannot read {}: {e}", resolved.display()),
    }
}

/// Write a backup or preset-pack JSON to `path` (bare filenames save inside the app's backups folder).
pub fn write_file(path: &str, content: &str) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return write_backup(content);
    }
    let mut target = if trimmed.contains('/') || trimmed.contains('\\') || trimmed.starts_with('~') {
        expand_tilde(trimmed)
    } else {
        app_backups_dir().join(trimmed)
    };
    if target.extension().is_none() {
        target.set_extension("json");
    }
    if let Some(parent) = target.parent() {
        if !parent.as_os_str().is_empty() {
            if let Err(e) = fs::create_dir_all(parent) {
                return format!("error: cannot create directory {}: {e}", parent.display());
            }
        }
    }
    match fs::write(&target, content) {
        Ok(()) => format!("Saved: {}", target.display()),
        Err(e) => format!("error: cannot write {}: {e}", target.display()),
    }
}
