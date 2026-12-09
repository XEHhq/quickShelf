//! Configuration system.
//!
//! `AppConfig` is the configuration for a QuickShelf application. It is loaded
//! from a TOML file, can be edited at runtime, and persisted back to disk.
//! Applications are configured without recompiling QuickShelf by editing this
//! TOML (or providing their own config file).

use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppConfig {
    pub title: String,
    pub view: String,
    pub theme: String,
    pub width_percent: u16,
    pub height_percent: u16,
    pub show_header: bool,
    pub show_footer: bool,
    pub show_details: bool,
    pub mouse: bool,
    pub config_file: Option<PathBuf>,
}

impl AppConfig {
    pub fn load() -> Self {
        Self::load_from(Self::default_path())
    }

    pub fn load_from(path: PathBuf) -> Self {
        if path.exists() {
            if let Ok(content) = fs::read_to_string(&path) {
                if let Ok(mut cfg) = toml::from_str::<AppConfig>(&content) {
                    cfg.config_file = Some(path);
                    return cfg;
                }
            }
        }
        let cfg = AppConfig {
            title: "QuickShelf App".into(),
            view: "root".into(),
            theme: "default".into(),
            width_percent: 92,
            height_percent: 92,
            show_header: true,
            show_footer: true,
            show_details: true,
            mouse: true,
            config_file: Some(Self::default_path()),
        };
        let _ = cfg.save();
        cfg
    }

    pub fn default_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("quickshelf")
            .join("config.toml")
    }

    pub fn save(&self) -> io::Result<()> {
        let default = Self::default_path();
        let path = self.config_file.as_deref().unwrap_or(default.as_path());
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let content = toml::to_string_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        fs::write(path, content)?;
        Ok(())
    }

    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn save_and_load_roundtrip() {
        let tmp = env::temp_dir().join(format!("quickshelf-test-{}.toml", std::process::id()));
        let mut cfg = AppConfig {
            title: "Roundtrip".into(),
            ..Default::default()
        };
        cfg.config_file = Some(tmp.clone());
        assert!(cfg.save().is_ok());
        let loaded = AppConfig::load_from(tmp.clone());
        assert_eq!(loaded.title, "Roundtrip");
        let _ = fs::remove_file(&tmp);
    }
}
