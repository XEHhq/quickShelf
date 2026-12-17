//! Core `Component` trait.
//!
//! Every visual element in QuickShelf (container, div, button, input, list,
//! panel, image) implements `Component`. Components own their local state,
//! render themselves into a `Frame`, and handle input events.

use crate::event::Event;
use crate::layout::{BoxModel, Rect};
use crate::state::AppState;
use ratatui::Frame;

/// Terminal backend used by QuickShelf.
pub type TerminalBackend = CrosstermBackend<Stdout>;

use ratatui::backend::CrosstermBackend;
use std::io::Stdout;

/// Unique identifier for a component instance.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ComponentId(pub String);

impl ComponentId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

impl std::fmt::Display for ComponentId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Result returned by `Component::handle_event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventOutcome {
    /// The event was handled and should not propagate further.
    Consumed,
    /// The event was not handled; other components / handlers may try.
    Ignored,
}

/// Every renderable, interactive element implements `Component`.
pub trait Component: Send + Sync {
    /// Stable identifier for this component (used for focus and lookup).
    fn id(&self) -> ComponentId;

    /// Render the component into the given frame area based on current state.
    fn render(&self, frame: &mut Frame<'_>, area: Rect, state: &AppState);

    /// Draw terminal-specific overlays after the frame has been flushed.
    fn after_render(&mut self, _area: Rect, _state: &mut AppState) {}

    /// Handle an input event. Return `Consumed` to stop propagation.
    fn handle_event(&mut self, event: &Event, state: &mut AppState) -> EventOutcome;

    /// Box model (padding / margin / border) applied around content.
    fn box_model(&self) -> BoxModel {
        BoxModel::none()
    }

    /// Whether this component can receive focus.
    fn wants_focus(&self) -> bool {
        false
    }

    /// Optional preferred size hint; `None` means "fill available space".
    fn preferred_size(&self, _state: &AppState) -> Option<(u16, u16)> {
        None
    }
}

/// A component with no visual output (useful for layout spacers / logic nodes).
pub struct Empty;

impl Component for Empty {
    fn id(&self) -> ComponentId {
        ComponentId::new("empty")
    }
    fn render(&self, _frame: &mut Frame<'_>, _area: Rect, _state: &AppState) {}
    fn handle_event(&mut self, _event: &Event, _state: &mut AppState) -> EventOutcome {
        EventOutcome::Ignored
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::AppState;

    struct Harness;

    impl Component for Harness {
        fn id(&self) -> ComponentId {
            ComponentId::new("harness")
        }
        fn render(&self, _: &mut Frame<'_>, _: Rect, _: &AppState) {}
        fn handle_event(&mut self, _: &Event, _: &mut AppState) -> EventOutcome {
            EventOutcome::Ignored
        }
    }

    #[test]
    fn id_and_outcome() {
        let c = Harness;
        assert_eq!(c.id().to_string(), "harness");
        assert_eq!(EventOutcome::Consumed as u8, 0);
        assert_eq!(EventOutcome::Ignored as u8, 1);
    }
}
