//! Application registration and lifecycle management.
//!
//! Applications are the functional units that run inside the QuickShelf
//! container. Each application implements [`Application`] and is registered
//! with an [`AppRegistry`]. The container manages the application lifecycle
//! (activate, deactivate, update, render) and routes events to the active
//! application.

use crate::component::Component;
use crate::event::{Event, KeyEvent, MouseEvent};
use crate::theme::Theme;
use ratatui::layout::Rect;
use ratatui::Frame;
use std::any::Any;

/// Lifecycle hooks for an application.
pub trait AppLifecycle: Send + Sync {
    /// Called when the application becomes active.
    fn on_activate(&mut self) {}

    /// Called when the application becomes inactive.
    fn on_deactivate(&mut self) {}

    /// Called each frame to update application state.
    fn update(&mut self) {}

    /// Handle an IPC message from an external process.
    fn handle_ipc(&mut self, _message: crate::ipc::IpcMessage) {
        let _ = _message;
    }
}

/// A QuickShelf application.
///
/// Applications own their own UI (a tree of [`Component`]s), state, and
/// event handling. The container renders the active application each frame
/// and routes keyboard/mouse/resize events to it.
pub trait Application: AppLifecycle + Any + Send + Sync {
    /// Unique application name.
    fn name(&self) -> &str;

    /// Application version.
    fn version(&self) -> &'static str {
        env!("CARGO_PKG_VERSION")
    }

    /// Application description.
    fn description(&self) -> &'static str {
        ""
    }

    /// Current theme.
    fn theme(&self) -> &Theme;

    /// Initialize the application with the container configuration.
    fn init(&mut self) {}
    fn wants_exit(&self) -> bool {
        false
    }

    /// Handle a keyboard event. Return true to exit the application.
    fn handle_key(&mut self, key: KeyEvent) -> bool {
        let _ = key;
        false
    }

    /// Handle a mouse event.
    fn handle_mouse(&mut self, event: MouseEvent) {
        let _ = event;
    }

    /// Handle a paste event (drag-and-drop / bracketed paste).
    fn handle_paste(&mut self, _text: &str) {
        let _ = _text;
    }

    /// Handle a terminal resize.
    fn handle_resize(&mut self, _width: u16, _height: u16) {
        let _ = _width;
        let _ = _height;
    }

    /// Render the application into the given area.
    fn render(&mut self, frame: &mut Frame, area: Rect);

    /// Help text for this application.
    fn help(&self) -> Option<&'static str> {
        None
    }

    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

/// Metadata for a registered application.
#[derive(Debug, Clone)]
pub struct AppMetadata {
    pub name: String,
    pub version: String,
    pub description: String,
}

/// Registry managing multiple applications and the active one.
pub struct AppRegistry {
    apps: Vec<Box<dyn Application>>,
    active_index: Option<usize>,
    initialized: Vec<bool>,
}

impl AppRegistry {
    pub fn new() -> Self {
        Self {
            apps: Vec::new(),
            active_index: None,
            initialized: Vec::new(),
        }
    }

    /// Register an application.
    pub fn register(&mut self, app: Box<dyn Application>) {
        self.apps.push(app);
        self.initialized.push(false);
    }

    pub fn len(&self) -> usize {
        self.apps.len()
    }

    pub fn is_empty(&self) -> bool {
        self.apps.is_empty()
    }

    pub fn get(&self, index: usize) -> Option<&dyn Application> {
        self.apps.get(index).map(|a| a.as_ref())
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut dyn Application> {
        self.apps.get_mut(index).map(|a| a.as_mut())
    }

    pub fn get_by_name(&self, name: &str) -> Option<&dyn Application> {
        self.apps
            .iter()
            .find(|a| a.name() == name)
            .map(|a| a.as_ref())
    }

    pub fn get_mut_by_name(&mut self, name: &str) -> Option<&mut dyn Application> {
        self.apps
            .iter_mut()
            .find(|a| a.name() == name)
            .map(|a| a.as_mut())
    }

    pub fn set_active(&mut self, index: usize) -> bool {
        if index < self.apps.len() {
            if self.active_index == Some(index) {
                return true;
            }
            if let Some(old) = self.active_index {
                self.apps[old].on_deactivate();
            }
            if !self.initialized[index] {
                self.apps[index].init();
                self.initialized[index] = true;
            }
            self.active_index = Some(index);
            self.apps[index].on_activate();
            true
        } else {
            false
        }
    }

    pub fn set_active_by_name(&mut self, name: &str) -> bool {
        if let Some(index) = self.apps.iter().position(|a| a.name() == name) {
            self.set_active(index)
        } else {
            false
        }
    }

    pub fn active(&self) -> Option<&dyn Application> {
        self.active_index.and_then(|i| self.get(i))
    }

    pub fn active_mut(&mut self) -> Option<&mut dyn Application> {
        let idx = self.active_index?;
        self.get_mut(idx)
    }

    pub fn active_index(&self) -> Option<usize> {
        self.active_index
    }

    pub fn list(&self) -> Vec<String> {
        self.apps.iter().map(|a| a.name().to_string()).collect()
    }

    pub fn metadata(&self) -> Vec<AppMetadata> {
        self.apps
            .iter()
            .map(|a| AppMetadata {
                name: a.name().to_string(),
                version: a.version().to_string(),
                description: a.description().to_string(),
            })
            .collect()
    }
}

impl Default for AppRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct CounterApp {
        name: &'static str,
        count: usize,
        theme: Theme,
    }

    impl AppLifecycle for CounterApp {}

    impl Application for CounterApp {
        fn name(&self) -> &str {
            self.name
        }

        fn theme(&self) -> &Theme {
            &self.theme
        }

        fn handle_key(&mut self, key: KeyEvent) -> bool {
            if matches!(key, KeyEvent::Char('+')) {
                self.count += 1;
                true
            } else {
                false
            }
        }
        fn render(&mut self, _frame: &mut ratatui::Frame, _area: Rect) {}
        fn as_any(&self) -> &dyn Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn Any {
            self
        }
    }

    #[test]
    fn registry_activates_and_routes() {
        let mut registry = AppRegistry::new();
        registry.register(Box::new(CounterApp {
            name: "counter",
            count: 0,
            theme: Theme::named("bitzdots"),
        }));
        assert!(registry.set_active(0));
        let app = registry.active_mut().unwrap();
        app.handle_key(KeyEvent::Char('+'));
        app.handle_key(KeyEvent::Char('+'));
        // count is internal; just verify no panic and active routing works.
        let _ = app;
    }
}
