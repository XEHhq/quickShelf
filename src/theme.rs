//! Theme system.
//!
//! Themes map named roles to RGB colors. QuickShelf ships with a built-in
//! default theme and can load additional themes from TOML/CSS-like files
//! provided by applications (never hardcoded to a specific deployment).

use ratatui::style::Color;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Theme {
    pub name: String,
    pub colors: HashMap<String, String>,
}

impl Theme {
    pub fn default_theme() -> Self {
        let mut colors = HashMap::new();
        colors.insert("background".into(), "#161b22".into());
        colors.insert("foreground".into(), "#c9d1d9".into());
        colors.insert("accent".into(), "#58a6ff".into());
        colors.insert("muted".into(), "#8b949e".into());
        colors.insert("selected".into(), "#238636".into());
        colors.insert("card".into(), "#21262d".into());
        colors.insert("border".into(), "#30363d".into());
        Self {
            name: "default".into(),
            colors,
        }
    }

    pub fn color(&self, role: &str) -> Color {
        parse_color(
            self.colors
                .get(role)
                .map(|s| s.as_str())
                .unwrap_or("#c9d1d9"),
        )
    }

    pub fn background(&self) -> Color {
        self.color("background")
    }
    pub fn foreground(&self) -> Color {
        self.color("foreground")
    }
    pub fn accent(&self) -> Color {
        self.color("accent")
    }
    pub fn muted(&self) -> Color {
        self.color("muted")
    }
    pub fn selected(&self) -> Color {
        self.color("selected")
    }
    pub fn card(&self) -> Color {
        self.color("card")
    }
    pub fn border(&self) -> Color {
        self.color("border")
    }
}

pub fn parse_color(value: &str) -> Color {
    let value = value.trim();
    let hex = value.trim_start_matches('#');
    let hex = hex.get(..6).unwrap_or(hex);
    if let Ok(rgb) = u32::from_str_radix(hex, 16) {
        if hex.len() == 6 {
            return Color::Rgb(
                ((rgb >> 16) & 0xff) as u8,
                ((rgb >> 8) & 0xff) as u8,
                (rgb & 0xff) as u8,
            );
        }
    }
    // rgb(...) / rgba(...) support
    let inner = value
        .strip_prefix("rgb(")
        .or_else(|| value.strip_prefix("rgba("))
        .and_then(|s| s.strip_suffix(')'));
    if let Some(inner) = inner {
        let parts: Vec<u8> = inner
            .split(',')
            .take(3)
            .filter_map(|p| p.trim().parse::<u8>().ok())
            .collect();
        if parts.len() == 3 {
            return Color::Rgb(parts[0], parts[1], parts[2]);
        }
    }
    Color::Reset
}

/// Load a theme from a TOML file with a `[colors]` table.
pub fn load_theme_from_file(path: &std::path::Path) -> io::Result<Theme> {
    let content = fs::read_to_string(path)?;
    // Accept either a full Theme TOML or a bare [colors] table.
    if let Ok(theme) = toml::from_str::<Theme>(&content) {
        return Ok(theme);
    }
    let colors: HashMap<String, String> = toml::from_str(&content).unwrap_or_default();
    Ok(Theme {
        name: path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("theme")
            .into(),
        colors,
    })
}

use std::io;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_hex_and_rgb() {
        assert_eq!(parse_color("#ff0000"), Color::Rgb(255, 0, 0));
        assert_eq!(parse_color("rgb(0,128,255)"), Color::Rgb(0, 128, 255));
    }
}
