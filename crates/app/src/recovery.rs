use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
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
    let dir = recovery_dir();
    fs::create_dir_all(&dir)?;
    // clear old
    if let Ok(rd) = fs::read_dir(&dir) {
        for e in rd.flatten() {
            let _ = fs::remove_file(e.path());
        }
    }
    for (i, entry) in entries.iter().enumerate() {
        let path = dir.join(format!("{i:03}.json"));
        fs::write(path, serde_json::to_string_pretty(entry)?)?;
    }
    Ok(())
}

pub fn load_recovery() -> Vec<RecoveryEntry> {
    let dir = recovery_dir();
    let mut out = Vec::new();
    let rd = match fs::read_dir(&dir) {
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
