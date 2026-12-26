//! QuickShelf — a lightweight, extensible terminal UI (TUI) framework and
//! application container for Linux under XEH HQ.
//!
//! Build custom TUI applications, file managers, configuration screens, image
//! browsers, and interactive menus without modifying the core framework.
//!
//! # Architecture
//!
//! - [`App`] — top-level application container; owns the component tree,
//!   plugin registry, event registry, configuration and state.
//! - [`Component`] — every renderable/interactive element (container, div,
//!   button, input, list, panel, image).
//! - [`Plugin`] — extend QuickShelf without touching core.
//! - [`Event`] / [`EventRegistry`] — normalized keyboard/mouse input plus
//!   configurable `onClick`, `onHover`, `onScroll`, `onKeyPress` handlers.
//! - [`AppConfig`] — TOML-driven configuration (no recompiling).
//! - [`Theme`] — named color roles loaded from application-provided files.
//! - [`ImageManager`] — terminal image rendering with capability detection,
//!   caching, scaling and graceful fallback.
//! - [`layout`] — constraint-based layout, alignment, padding, margin, border.
//! - [`state`] — shared application state.
//! - [`shortcuts`] — controlled external command execution.
//!
//! # Example
//!
//! ```no_run
//! use quickshelf::{App, AppConfig};
//! use quickshelf::component::{Component, ComponentId};
//! use quickshelf::event::Event;
//! use quickshelf::component::EventOutcome;
//! use quickshelf::state::AppState;
//!
//! struct Hello;
//! impl Component for Hello {
//!     fn id(&self) -> ComponentId { ComponentId::new("hello") }
//!     fn render(&self, frame: &mut ratatui::Frame<'_>, area: ratatui::layout::Rect, _state: &AppState) {
//!         let _ = frame;
//!         let _ = area;
//!     }
//!     fn handle_event(&mut self, _event: &Event, _state: &mut AppState) -> EventOutcome {
//!         EventOutcome::Ignored
//!     }
//! }
//!
//! fn main() -> std::io::Result<()> {
//!     let mut app = App::new()?;
//!     app.add_component(Box::new(Hello));
//!     app.run()
//! }
//! ```

pub mod app;
pub mod component;
pub mod config;
pub mod event;
pub mod image;
pub mod layout;
pub mod plugin;
pub mod renderer;
pub mod shortcuts;
pub mod state;
pub mod storage;
pub mod theme;
pub mod window;

pub mod components;

pub use app::App;
pub use component::{Component, ComponentId, EventOutcome};
pub use config::AppConfig;
pub use event::{Event, EventRegistry, HandlerId, HandlerKind};
pub use image::{ImageCapability, ImageItem, ImageManager, RenderedImage, ScaleMode};
pub use layout::{
    centered_rect, horizontal, split_eq, vertical, Alignment, BoxModel, Constraint, Direction,
    Layout as LayoutBuilder, Rect,
};
pub use plugin::{Plugin, PluginRegistry};
pub use renderer::Renderer;
pub use shortcuts::ShortcutManager;
pub use state::AppState;
pub use theme::{load_theme_from_file, parse_color, Theme};

pub use components::{Button, Container, Div, Image, Input, List, Panel};

/// Version of the QuickShelf framework.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn version_is_nonempty() {
        assert!(!VERSION.is_empty());
    }
}
