use crate::fs_utils::write_atomic;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub font_size: f32,
    pub typography_version: u32,
    pub ui_scale: f32,
    pub tab_size: usize,
    pub autosave_seconds: u64,
    pub autosave: bool,
    pub restore_session: bool,
    pub line_numbers: bool,
    pub highlight_current_line: bool,
    pub match_brackets: bool,
    pub indent_guides: bool,
    pub minimap: bool,
    pub keybindings: EditorKeybindings,
    pub snippets: std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>,
    pub run_command: String,
    /// Vacío = usar `$SHELL` (o `COMSPEC` en Windows).
    pub terminal_shell: String,
    /// Idioma de la interfaz: "es" o "en".
    pub language: String,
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
            font_size: 17.0,
            typography_version: 1,
            ui_scale: 1.0,
            tab_size: 4,
            autosave_seconds: 2,
            // Safer default for a beta: only write to disk on explicit request.
            autosave: false,
            restore_session: true,
            line_numbers: true,
            highlight_current_line: true,
            match_brackets: true,
            indent_guides: true,
            minimap: false,
            keybindings: EditorKeybindings::default(),
            snippets: Default::default(),
            run_command: String::new(),
            terminal_shell: String::new(),
            language: String::new(),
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

    /// Returns the loaded config and an error message when the existing file
    /// could not be read or parsed. Callers must not silently overwrite a
    /// config file after a failed load.
    pub fn load_with_error() -> (Self, Option<String>) {
        let path = Self::path();
        match fs::read_to_string(&path) {
            Ok(source) => match Self::from_toml(&source) {
                Ok(config) => (config, None),
                Err(error) => (
                    Self::default(),
                    Some(format!(
                        "La configuración existente no es válida ({}): {error}. No se sobrescribirá automáticamente.",
                        path.display()
                    )),
                ),
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (Self::default(), None),
            Err(error) => (
                Self::default(),
                Some(format!(
                    "No se pudo leer la configuración ({}): {error}",
                    path.display()
                )),
            ),
        }
    }

    fn from_toml(source: &str) -> Result<Self> {
        let values: toml::Value = toml::from_str(source)?;
        let mut config: Self = values.clone().try_into()?;
        // Upgrade only the unmistakable legacy defaults (13px + 0.8 scale).
        // Other sizes are left alone because they may be deliberate preferences.
        if values.get("typography_version").is_none()
            && (config.ui_scale - 0.8).abs() < 0.001
            && (config.font_size - 13.0).abs() < 0.001
        {
            config.ui_scale = 1.0;
            config.font_size = 17.0;
        }
        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> Result<()> {
        anyhow::ensure!(
            self.font_size.is_finite() && (6.0..=96.0).contains(&self.font_size),
            "font_size debe estar entre 6 y 96"
        );
        anyhow::ensure!(
            self.ui_scale.is_finite() && (0.5..=3.0).contains(&self.ui_scale),
            "ui_scale debe estar entre 0.5 y 3.0"
        );
        anyhow::ensure!(
            (1..=16).contains(&self.tab_size),
            "tab_size debe estar entre 1 y 16"
        );
        anyhow::ensure!(
            (1..=3600).contains(&self.autosave_seconds),
            "autosave_seconds debe estar entre 1 y 3600"
        );
        Ok(())
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path();
        let s = toml::to_string_pretty(self)?;
        write_atomic(&path, s.as_bytes())?;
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
            14.0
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

    #[test]
    fn invalid_toml_is_reported_as_error() {
        assert!(Config::from_toml("font_size = [").is_err());
        assert!(Config::from_toml("font_size = \"grande\"").is_err());
        assert!(Config::from_toml("font_size = 0.0").is_err());
        assert!(Config::from_toml("ui_scale = nan").is_err());
        assert!(Config::from_toml("tab_size = 0").is_err());
        assert!(Config::from_toml("autosave_seconds = 0").is_err());
    }

    #[test]
    fn default_config_does_not_autosave() {
        assert!(!Config::default().autosave);
    }
}
