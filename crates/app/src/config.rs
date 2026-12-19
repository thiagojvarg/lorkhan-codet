use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub theme: String,
    pub font_size: f32,
    pub typography_version: u32,
    pub ui_scale: f32,
    pub tab_size: usize,
    pub autosave_seconds: u64,
    pub autosave: bool,
    pub format_on_save: bool, // manual by default (false)
    pub restore_session: bool,
    pub line_numbers: bool,
    pub highlight_current_line: bool,
    pub match_brackets: bool,
    pub indent_guides: bool,
    pub minimap: bool,
    pub keybindings: EditorKeybindings,
    pub snippets: std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>,
    pub run_command: String,
    pub lsp: LspConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct EditorKeybindings {
    pub split: String,
    pub next_occurrence: String,
    pub all_occurrences: String,
}

impl Default for EditorKeybindings {
    fn default() -> Self {
        Self {
            split: "Ctrl+Backslash".into(),
            next_occurrence: "Ctrl+D".into(),
            all_occurrences: "Ctrl+Shift+L".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LspConfig {
    pub rust_analyzer: String,
    pub typescript_language_server: String,
    pub pylsp: String,
    pub gopls: String,
    pub clangd: String,
    pub html_language_server: String,
    pub css_language_server: String,
    pub json_language_server: String,
    pub yaml_language_server: String,
}

impl Default for LspConfig {
    fn default() -> Self {
        Self {
            rust_analyzer: "rust-analyzer".into(),
            typescript_language_server: "typescript-language-server".into(),
            pylsp: "pylsp".into(),
            gopls: "gopls".into(),
            clangd: "clangd".into(),
            html_language_server: "vscode-html-language-server".into(),
            css_language_server: "vscode-css-language-server".into(),
            json_language_server: "vscode-json-language-server".into(),
            yaml_language_server: "yaml-language-server".into(),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: "dark".into(),
            font_size: 17.0,
            typography_version: 1,
            ui_scale: 1.0,
            tab_size: 4,
            autosave_seconds: 2,
            autosave: true,
            format_on_save: false,
            restore_session: true,
            line_numbers: true,
            highlight_current_line: true,
            match_brackets: true,
            indent_guides: true,
            minimap: false,
            keybindings: EditorKeybindings::default(),
            snippets: Default::default(),
            run_command: String::new(),
            lsp: LspConfig::default(),
        }
    }
}

impl Config {
    pub fn path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("codet")
            .join("config.toml")
    }

    pub fn load() -> Self {
        let path = Self::path();
        if let Ok(s) = fs::read_to_string(&path) {
            Self::from_toml(&s).unwrap_or_default()
        } else {
            Self::default()
        }
    }

    fn from_toml(source: &str) -> Result<Self> {
        let values: toml::Value = toml::from_str(source)?;
        let mut config: Self = values.clone().try_into()?;
        // Upgrade only the old defaults. Explicitly saved preferences remain intact.
        if values.get("typography_version").is_none() {
            if (config.ui_scale - 0.8).abs() < 0.001 && (config.font_size - 13.0).abs() < 0.001 {
                config.ui_scale = 1.0;
                config.font_size = 17.0;
            } else if (config.font_size - 14.0).abs() < 0.001 {
                config.font_size = 17.0;
            }
        }
        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let s = toml::to_string_pretty(self)?;
        fs::write(path, s)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrades_legacy_font_defaults_without_overriding_custom_sizes() {
        assert_eq!(Config::default().font_size, 17.0);
        assert_eq!(
            Config::from_toml("font_size = 14.0").unwrap().font_size,
            17.0
        );
        let old = Config::from_toml("font_size = 13.0\nui_scale = 0.8").unwrap();
        assert_eq!((old.font_size, old.ui_scale), (17.0, 1.0));
        assert_eq!(
            Config::from_toml("font_size = 19.0").unwrap().font_size,
            19.0
        );
        assert_eq!(
            Config::from_toml("font_size = 14.0\ntypography_version = 1")
                .unwrap()
                .font_size,
            14.0
        );
    }
}
