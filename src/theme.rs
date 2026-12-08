//! Theme and styling infrastructure for QuickShelf.
//!
//! A `Theme` holds the resolved color palette used by the renderer and
//! components. Themes can be customized at runtime and applied live.

use ratatui::style::Color;

/// A resolved color theme.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub name: String,
    pub accent: Color,
    pub background: Color,
    pub foreground: Color,
    pub muted: Color,
    pub selected: Color,
    pub card: Color,
}

impl Theme {
    /// Create a theme from explicit colors.
    pub fn new(
        name: impl Into<String>,
        accent: Color,
        background: Color,
        foreground: Color,
        muted: Color,
        selected: Color,
        card: Color,
    ) -> Self {
        Self {
            name: name.into(),
            accent,
            background,
            foreground,
            muted,
            selected,
            card,
        }
    }

    /// Default bitzdots dark theme.
    pub fn default_theme() -> Self {
        Self::named("bitzdots")
    }

    /// A named built-in theme.
    pub fn named(name: &str) -> Self {
        match name {
            "bitzdots" => Self::new(
                "bitzdots",
                Color::Rgb(212, 100, 120),
                Color::Rgb(22, 13, 17),
                Color::Rgb(248, 228, 223),
                Color::Rgb(212, 168, 162),
                Color::Rgb(53, 24, 44),
                Color::Rgb(38, 20, 32),
            ),
            "tokyonight" => Self::new(
                "tokyonight",
                Color::Rgb(187, 154, 247),
                Color::Rgb(26, 27, 38),
                Color::Rgb(192, 202, 245),
                Color::Rgb(86, 95, 137),
                Color::Rgb(59, 66, 97),
                Color::Rgb(36, 40, 59),
            ),
            "catppuccin" => Self::new(
                "catppuccin",
                Color::Rgb(245, 194, 231),
                Color::Rgb(30, 30, 46),
                Color::Rgb(205, 214, 244),
                Color::Rgb(108, 112, 134),
                Color::Rgb(49, 50, 68),
                Color::Rgb(24, 24, 37),
            ),
            "nord" => Self::new(
                "nord",
                Color::Rgb(136, 192, 208),
                Color::Rgb(46, 52, 64),
                Color::Rgb(236, 239, 244),
                Color::Rgb(76, 86, 106),
                Color::Rgb(59, 66, 82),
                Color::Rgb(59, 66, 82),
            ),
            "dracula" => Self::new(
                "dracula",
                Color::Rgb(189, 147, 249),
                Color::Rgb(40, 42, 54),
                Color::Rgb(248, 248, 242),
                Color::Rgb(98, 114, 164),
                Color::Rgb(68, 71, 90),
                Color::Rgb(68, 71, 90),
            ),
            "gruvbox" => Self::new(
                "gruvbox",
                Color::Rgb(211, 134, 155),
                Color::Rgb(40, 40, 40),
                Color::Rgb(235, 219, 178),
                Color::Rgb(146, 131, 116),
                Color::Rgb(60, 56, 54),
                Color::Rgb(60, 56, 54),
            ),
            "everforest" => Self::new(
                "everforest",
                Color::Rgb(230, 126, 128),
                Color::Rgb(45, 53, 59),
                Color::Rgb(211, 198, 170),
                Color::Rgb(133, 146, 137),
                Color::Rgb(58, 70, 76),
                Color::Rgb(52, 63, 68),
            ),
            "rose-pine" => Self::new(
                "rose-pine",
                Color::Rgb(235, 111, 146),
                Color::Rgb(25, 23, 36),
                Color::Rgb(224, 222, 240),
                Color::Rgb(110, 106, 134),
                Color::Rgb(38, 35, 58),
                Color::Rgb(31, 29, 46),
            ),
            _ => Self::default_theme(),
        }
    }

    /// List built-in theme names.
    pub fn builtin_names() -> Vec<&'static str> {
        vec![
            "bitzdots", "default", "tokyonight", "catppuccin", "nord",
            "dracula", "gruvbox", "everforest", "rose-pine",
        ]
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::default_theme()
    }
}
