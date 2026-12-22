use crate::fs_utils::{ensure_private_dir, write_atomic_private};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoveryEntry {
    pub original_path: Option<String>,
    pub name: String,
    pub text: String,
}

pub fn recovery_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("codet")
        .join("recovery")
}

pub fn save_recovery(entries: &[RecoveryEntry]) -> Result<()> {
    save_recovery_in(&recovery_dir(), entries)
}

fn save_recovery_in(dir: &Path, entries: &[RecoveryEntry]) -> Result<()> {
    ensure_private_dir(dir)?;
    let mut expected = HashSet::new();
    for (i, entry) in entries.iter().enumerate() {
        let name = format!("{i:03}.json");
        expected.insert(name.clone());
        let path = dir.join(name);
        write_atomic_private(&path, serde_json::to_string_pretty(entry)?.as_bytes())?;
    }
    // Remove stale snapshots only after the new ones were written safely.
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let path = e.path();
            if path.extension().and_then(|x| x.to_str()) != Some("json") {
                continue;
            }
            let name = e.file_name().to_string_lossy().to_string();
            if !expected.contains(&name) {
                let _ = fs::remove_file(path);
            }
        }
    }
    Ok(())
}

pub fn load_recovery() -> Vec<RecoveryEntry> {
    load_recovery_from(&recovery_dir())
}

fn load_recovery_from(dir: &Path) -> Vec<RecoveryEntry> {
    let mut out = Vec::new();
    let rd = match fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return out,
    };
    let mut files: Vec<_> = rd.flatten().map(|e| e.path()).collect();
    files.sort();
    for p in files {
        if p.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        if let Ok(s) = fs::read_to_string(&p)
            && let Ok(entry) = serde_json::from_str::<RecoveryEntry>(&s)
        {
            out.push(entry);
        }
    }
    out
}

pub fn clear_recovery() -> Result<()> {
    let dir = recovery_dir();
    if dir.exists() {
        for e in fs::read_dir(&dir)?.flatten() {
            let _ = fs::remove_file(e.path());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "lorkhan-recovery-{name}-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ))
    }

    #[test]
    fn saves_loads_and_removes_stale_entries() {
        let dir = temp_dir("roundtrip");
        let entries = vec![
            RecoveryEntry {
                original_path: Some("/tmp/a.rs".into()),
                name: "a.rs".into(),
                text: "fn main() {}".into(),
            },
            RecoveryEntry {
                original_path: None,
                name: "untitled".into(),
                text: "draft".into(),
            },
        ];
        save_recovery_in(&dir, &entries).unwrap();
        assert_eq!(load_recovery_from(&dir), entries);
        save_recovery_in(&dir, &entries[..1]).unwrap();
        assert_eq!(load_recovery_from(&dir), entries[..1].to_vec());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let dir_mode = fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
            assert_eq!(dir_mode, 0o700);
            let file_mode = fs::metadata(dir.join("000.json"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(file_mode, 0o600);
        }
        let _ = fs::remove_dir_all(&dir);
    }
}
