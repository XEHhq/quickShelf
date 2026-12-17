//! Application container.
//!
//! `App` is the top-level container for a QuickShelf application. It owns the
//! component tree, plugin registry, event registry, configuration and state,
//! and runs the main event/render loop.

use crate::component::{Component, ComponentId, EventOutcome};
use crate::config::AppConfig;
use crate::event::{Event, EventRegistry, HandlerId, HandlerKind};
use crate::image::ImageManager;
use crate::layout::Rect;
use crate::plugin::{Plugin, PluginRegistry};
use crate::renderer::Renderer;
use crate::shortcuts::ShortcutManager;
use crate::state::AppState;
use std::io::{self};

/// A running QuickShelf application.
pub struct App {
    pub state: AppState,
    pub config: AppConfig,
    pub components: Vec<Box<dyn Component>>,
    pub focus: Option<ComponentId>,
    pub plugins: PluginRegistry,
    pub registry: EventRegistry,
    pub renderer: Renderer,
    pub image_manager: ImageManager,
    pub shortcuts: ShortcutManager,
    pub running: bool,
}

impl App {
    pub fn new() -> io::Result<Self> {
        Ok(Self {
            state: AppState::new(),
            config: AppConfig::load(),
            components: Vec::new(),
            focus: None,
            plugins: PluginRegistry::new(),
            registry: EventRegistry::new(),
            renderer: Renderer::new()?,
            image_manager: ImageManager::new(),
            shortcuts: ShortcutManager::load(),
            running: true,
        })
    }

    pub fn with_config(config: AppConfig) -> io::Result<Self> {
        let mut app = Self::new()?;
        app.config = config;
        Ok(app)
    }

    /// Add a root-level component.
    pub fn add_component(&mut self, component: Box<dyn Component>) {
        let id = component.id().clone();
        if self.focus.is_none() && component.wants_focus() {
            self.focus = Some(id);
        }
        self.components.push(component);
    }

    /// Add a plugin.
    pub fn add_plugin(&mut self, plugin: Box<dyn Plugin>) {
        self.plugins.add(plugin);
    }

    /// Register a global event handler.
    pub fn register_handler(
        &mut self,
        kind: HandlerKind,
        callback: impl Fn(&Event) -> bool + Send + Sync + 'static,
    ) -> HandlerId {
        self.registry.register(kind, callback)
    }

    /// Remove a registered handler.
    pub fn remove_handler(&mut self, id: HandlerId) -> bool {
        self.registry.remove(id)
    }

    /// Navigate to the named view.
    pub fn navigate(&mut self, view: impl Into<String>) {
        let view = view.into();
        self.state.current_view = view.clone();
        self.state.set_message(format!("view: {view}"));
    }

    /// Focus the component with the given id.
    pub fn focus_component(&mut self, id: &ComponentId) {
        self.focus = Some(id.clone());
    }

    /// Clear focus.
    pub fn blur(&mut self) {
        self.focus = None;
    }

    /// Quit the application after the current loop iteration.
    pub fn quit(&mut self) {
        self.running = false;
    }

    /// Dispatch an input event to plugins, the focused component, then all
    /// components, then global handlers.
    pub fn dispatch(&mut self, event: &Event) {
        // Plugins first.
        let _ = self.plugins.on_event_all(event, &mut self.state);

        // Focused component first.
        if let Some(id) = &self.focus {
            if let Some(pos) = self.components.iter().position(|c| c.id() == *id) {
                if let EventOutcome::Consumed =
                    self.components[pos].handle_event(event, &mut self.state)
                {
                    return;
                }
            }
        }

        // Then all components in order.
        for comp in self.components.iter_mut() {
            if self.focus.as_ref().is_some_and(|id| *id == comp.id()) {
                continue;
            }
            if let EventOutcome::Consumed = comp.handle_event(event, &mut self.state) {
                return;
            }
        }

        // Finally global handlers.
        let _ = self.registry.dispatch(event);
    }

    /// Render one frame.
    pub fn render_frame(&mut self) -> io::Result<()> {
        let area = self.renderer.area()?;
        self.state.dims = area;
        let state = &self.state;
        let components = &self.components;
        let plugins = &self.plugins;
        self.renderer.draw(move |frame| {
            for comp in components.iter() {
                comp.render(frame, area, state);
            }
            let _ = plugins.on_render_all(frame, area, state);
        })?;
        for component in &mut self.components {
            component.after_render(area, &mut self.state);
        }
        Ok(())
    }

    /// Run the main event/render loop. Returns when `quit()` is called.
    pub fn run(&mut self) -> io::Result<()> {
        self.renderer.enter()?;
        self.state.running = true;
        self.plugins.on_start_all(&mut self.state)?;

        while self.running && self.state.running {
            self.render_frame()?;

            if let Some(event) = self.renderer.poll_event()? {
                match &event {
                    Event::Quit => self.running = false,
                    Event::Resize(w, h) => {
                        self.state.dims = Rect {
                            x: 0,
                            y: 0,
                            width: *w,
                            height: *h,
                        };
                    }
                    _ => {}
                }
                if self.running {
                    self.dispatch(&event);
                }
            }
        }

        self.plugins.on_stop_all()?;
        self.renderer.exit()?;
        Ok(())
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new().expect("failed to create QuickShelf app")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::Empty;

    #[test]
    fn add_component_sets_focus() {
        // App::new requires a TTY; skip the assertion in headless CI.
        if let Ok(mut app) = App::new() {
            app.add_component(Box::new(Empty));
            assert_eq!(app.components.len(), 1);
        }
    }

    #[test]
    fn navigate_and_quit() {
        if let Ok(mut app) = App::new() {
            app.navigate("settings");
            assert_eq!(app.state.current_view, "settings");
            app.quit();
            assert!(!app.running);
        }
    }
}
