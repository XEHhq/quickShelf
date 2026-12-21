//! Application state container.
//!
//! `AppState` holds the global, cross-component state of a running QuickShelf
//! application (current view, status message, lifecycle flag, terminal size).
//! Individual components own their own local state (selection index, text
//! input, scroll offset, etc.) so the framework stays component-oriented and
//! does not require a global state monolith.

use crate::layout::Rect;
use ratatui::{
    style::{Color, Modifier, Style},
    widgets::Paragraph,
    Frame,
};

use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct AppState {
    /// The currently active view / screen identifier.
    pub current_view: String,
    /// Status / message shown to the user (e.g. in a footer or toast).
    pub message: String,
    /// Persistent warning shown until the application clears it.
    pub warning: Option<String>,
    /// Whether the application main loop should keep running.
    pub running: bool,
    /// Last known terminal dimensions.
    pub dims: Rect,
    /// Opaque named values shared between components and plugins.
    pub shared: HashMap<String, serde_json::Value>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            current_view: "root".into(),
            message: String::new(),
            warning: None,
            running: true,
            dims: Rect::default(),
            shared: HashMap::new(),
        }
    }

    pub fn set_message(&mut self, message: impl Into<String>) {
        self.message = message.into();
    }

    pub fn clear_message(&mut self) {
        self.message.clear();
    }

    /// Publish a persistent warning with higher priority than status messages.
    pub fn warn(&mut self, warning: impl Into<String>) {
        self.warning = Some(warning.into());
    }

    pub fn clear_warning(&mut self) {
        self.warning = None;
    }

    /// Draw a warning, status message, or fallback help in the supplied area.
    pub fn render_notice(&self, frame: &mut Frame<'_>, area: Rect, help: &str) {
        let message = if self.message.is_empty() {
            help
        } else {
            &self.message
        };
        let paragraph = match &self.warning {
            Some(warning) => Paragraph::new(warning.as_str()).style(
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            None => Paragraph::new(message),
        };
        frame.render_widget(paragraph, area);
    }

    pub fn get_shared(&self, key: &str) -> Option<&serde_json::Value> {
        self.shared.get(key)
    }

    pub fn set_shared(&mut self, key: impl Into<String>, value: serde_json::Value) {
        self.shared.insert(key.into(), value);
    }

    pub fn remove_shared(&mut self, key: &str) -> Option<serde_json::Value> {
        self.shared.remove(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warnings_survive_status_changes_until_cleared() {
        let mut state = AppState::new();
        state.warn("Unsaved settings");
        state.set_message("Editing");
        state.clear_message();
        assert_eq!(state.warning.as_deref(), Some("Unsaved settings"));
        state.clear_warning();
        assert!(state.warning.is_none());
    }

    #[test]
    fn shared_values_roundtrip() {
        let mut state = AppState::new();
        state.set_shared("theme", serde_json::json!("catppuccin"));
        assert_eq!(
            state.get_shared("theme"),
            Some(&serde_json::json!("catppuccin"))
        );
        state.remove_shared("theme");
        assert!(state.get_shared("theme").is_none());
    }
}
