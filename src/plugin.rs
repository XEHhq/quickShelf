//! Plugin infrastructure.
//!
//! Plugins extend QuickShelf without touching the framework core. A plugin
//! hooks into the application lifecycle (start, event, render, stop) and can
//! drive custom screens, actions, or integrations.

use crate::event::Event;
use crate::layout::Rect;
use ratatui::Frame;
use std::io;

/// A plugin extending QuickShelf. Implementations must be `Send + Sync`.
pub trait Plugin: Send + Sync {
    /// Unique plugin name.
    fn name(&self) -> &str;

    /// Called once when the application starts.
    fn on_start(&mut self, _state: &mut crate::state::AppState) -> io::Result<()> {
        Ok(())
    }

    /// Called for every input event. Return `Ok(EventOutcome::Consumed)` to
    /// stop propagation to other components/handlers.
    fn on_event(
        &mut self,
        _event: &Event,
        _state: &mut crate::state::AppState,
    ) -> io::Result<crate::component::EventOutcome> {
        Ok(crate::component::EventOutcome::Ignored)
    }

    /// Called during each render pass. Plugins may render custom UI into `area`.
    fn on_render(
        &self,
        _frame: &mut Frame<'_>,
        _area: Rect,
        _state: &crate::state::AppState,
    ) -> io::Result<()> {
        Ok(())
    }

    /// Called once when the application stops.
    fn on_stop(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A registry of active plugins, preserving registration order.
#[derive(Default)]
pub struct PluginRegistry {
    plugins: Vec<Box<dyn Plugin>>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, plugin: Box<dyn Plugin>) {
        self.plugins.push(plugin);
    }

    pub fn names(&self) -> Vec<&str> {
        self.plugins.iter().map(|p| p.name()).collect()
    }

    pub fn on_start_all(&mut self, state: &mut crate::state::AppState) -> io::Result<()> {
        for p in &mut self.plugins {
            p.on_start(state)?;
        }
        Ok(())
    }

    pub fn on_event_all(
        &mut self,
        event: &Event,
        state: &mut crate::state::AppState,
    ) -> io::Result<bool> {
        let mut consumed = false;
        for p in &mut self.plugins {
            if p.on_event(event, state)? == crate::component::EventOutcome::Consumed {
                consumed = true;
            }
        }
        Ok(consumed)
    }

    pub fn on_render_all(
        &self,
        frame: &mut Frame<'_>,
        area: Rect,
        state: &crate::state::AppState,
    ) -> io::Result<()> {
        for p in &self.plugins {
            p.on_render(frame, area, state)?;
        }
        Ok(())
    }

    pub fn on_stop_all(&mut self) -> io::Result<()> {
        for p in &mut self.plugins {
            p.on_stop()?;
        }
        Ok(())
    }

    pub fn find_by_name(&self, name: &str) -> Option<&dyn Plugin> {
        self.plugins
            .iter()
            .find(|p| p.name() == name)
            .map(|p| p.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::AppState;

    struct Hello;
    impl Plugin for Hello {
        fn name(&self) -> &str {
            "hello"
        }
    }

    #[test]
    fn registry_add_and_names() {
        let mut reg = PluginRegistry::new();
        reg.add(Box::new(Hello));
        assert_eq!(reg.names(), vec!["hello"]);
        let mut state = AppState::new();
        assert!(reg.on_start_all(&mut state).is_ok());
    }
}
