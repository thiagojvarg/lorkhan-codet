use crate::fs_utils::write_atomic;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionData {
    pub workspace: Option<String>,
    #[serde(default)]
    pub recent_workspaces: Vec<String>,
    pub open_files: Vec<String>,
    pub active_file: Option<String>,
    #[serde(default)]
    pub beta_notice_dismissed: bool,
}

impl SessionData {
    pub fn path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("codet")
            .join("session.json")
    }

    pub fn load() -> Self {
        Self::load_from(&Self::path())
    }

    fn load_from(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<()> {
        self.save_to(&Self::path())
    }

    fn save_to(&self, path: &Path) -> Result<()> {
        write_atomic(path, serde_json::to_string_pretty(self)?.as_bytes())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    #[test]
    fn session_roundtrips_and_reads_old_files_without_new_fields() {
        let path = std::env::temp_dir().join(format!(
            "lorkhan-session-{}-{}.json",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let old =
            r#"{"workspace":"/tmp/ws","open_files":["/tmp/ws/a.rs"],"active_file":"/tmp/ws/a.rs"}"#;
        fs::write(&path, old).unwrap();
        let loaded = SessionData::load_from(&path);
        assert_eq!(loaded.workspace.as_deref(), Some("/tmp/ws"));
        assert!(!loaded.beta_notice_dismissed);
        assert!(loaded.recent_workspaces.is_empty());

        let mut session = loaded;
        session.beta_notice_dismissed = true;
        session.recent_workspaces.push("/tmp/ws".into());
        session.save_to(&path).unwrap();
        let reloaded = SessionData::load_from(&path);
        assert!(reloaded.beta_notice_dismissed);
        assert_eq!(reloaded.recent_workspaces, vec!["/tmp/ws".to_string()]);
        let _ = fs::remove_file(&path);
    }
}
