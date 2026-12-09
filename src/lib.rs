//! QuickShelf - Extensible TUI Application Container and UI Framework.
//!
//! QuickShelf provides a reusable terminal UI infrastructure for building
//! mouse-and-keyboard-driven terminal applications. Developers construct
//! interfaces from composable components, attach event handlers, define
//! layouts, and register applications that run inside the container.
//!
//! # Architecture
//!
//! - [`renderer`] - Terminal rendering engine (ratatui + crossterm)
//! - [`component`] - DIY component-based UI system (Container, Div, Button, ...)
//! - [`layout`] - Flexible layout engine (horizontal/vertical, padding, alignment, scroll)
//! - [`event`] - Mouse and keyboard event handling with focus management
//! - [`app`] - Application trait, registry, and lifecycle management
//! - [`runtime`] - Main event loop and application container
//! - [`theme`] - Theme and styling infrastructure
//!
//! Existing infrastructure is preserved under [`config`], [`images`], [`ipc`],
//! [`shortcuts`], and [`themes`].

pub mod app;
pub mod component;
pub mod document;
pub mod event;
pub mod image_container;
pub mod layout;
pub mod renderer;
pub mod runtime;
pub mod theme;

// Preserved infrastructure modules.
pub mod config;
pub mod images;
pub mod ipc;
pub mod shortcuts;
pub mod themes;

// Re-export the most commonly used framework types.
pub use app::{Application, AppLifecycle, AppRegistry};
pub use component::{
    Button, Component, Container, Div, Input, List, Panel, Scrollable, Text,
};
pub use event::{Event, FocusManager, KeyEvent, MouseEvent};
pub use image_container::{ImageCapabilities, ImageContainer, ImageProtocol};
pub use layout::{Alignment, Constraint, Direction, Layout, Padding};
pub use renderer::Renderer;
pub use runtime::Runtime;
pub use theme::Theme;
