//! Application runtime — the main event loop and container.
//!
//! `Runtime` owns the renderer and the application registry, drives the
//! draw/event loop, routes input to the active application, and handles
//! terminal resizing and clean shutdown.

use crate::app::{AppRegistry, Application};
use crate::event::Event;
use crate::renderer::{poll_event, Renderer};
use crate::theme::Theme;
use std::io;
use std::time::Duration;

/// Configuration for the runtime loop.
#[derive(Debug, Clone)]
pub struct RuntimeConfig {
    /// Target frame rate (upper bound). The loop polls events with this
    /// timeout so the UI stays responsive without busy-spinning.
    pub fps: u16,
    /// Whether to capture the mouse.
    pub mouse: bool,
    /// Whether to enable bracketed paste.
    pub bracketed_paste: bool,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            fps: 60,
            mouse: true,
            bracketed_paste: true,
        }
    }
}

/// The QuickShelf application container.
pub struct Runtime {
    config: RuntimeConfig,
    renderer: Renderer,
    registry: AppRegistry,
    running: bool,
    frame_duration: Duration,
}

impl Runtime {
    /// Create a new runtime with a theme and empty registry.
    pub fn new(theme: Theme) -> io::Result<Self> {
        Self::with_config(theme, RuntimeConfig::default())
    }

    /// Create a runtime with custom configuration.
    pub fn with_config(theme: Theme, config: RuntimeConfig) -> io::Result<Self> {
        let renderer = Renderer::new(theme)?;
        let frame_duration = Duration::from_millis(1000 / config.fps.max(1) as u64);
        Ok(Self {
            config,
            renderer,
            registry: AppRegistry::new(),
            running: false,
            frame_duration,
        })
    }

    /// Register an application with the container.
    pub fn register(&mut self, app: Box<dyn Application>) {
        self.registry.register(app);
    }

    /// Set the active application by index.
    pub fn set_active(&mut self, index: usize) -> bool {
        self.registry.set_active(index)
    }

    /// Set the active application by name.
    pub fn set_active_by_name(&mut self, name: &str) -> bool {
        self.registry.set_active_by_name(name)
    }

    /// Access the application registry.
    pub fn registry(&self) -> &AppRegistry {
        &self.registry
    }

    pub fn registry_mut(&mut self) -> &mut AppRegistry {
        &mut self.registry
    }

    /// Access the renderer.
    pub fn renderer(&self) -> &Renderer {
        &self.renderer
    }

    pub fn renderer_mut(&mut self) -> &mut Renderer {
        &mut self.renderer
    }

    /// Initialize the terminal and the active application.
    pub fn start(&mut self) -> io::Result<()> {
        self.renderer
            .init_with_options(self.config.mouse, self.config.bracketed_paste)?;
        self.running = true;
        if self.registry.active_index().is_none() {
            self.registry.set_active(0);
        }
        Ok(())
    }

    /// Run the main event loop until an application requests exit.
    pub fn run(&mut self) -> io::Result<()> {
        self.start()?;

        while self.running {
            let start = std::time::Instant::now();

            // Draw the active application.
            if let Some(app) = self.registry.active_mut() {
                self.renderer.draw(|frame, full_area| {
                    app.render(frame, full_area);
                })?;
            }

            // Poll and route events.
            match poll_event(self.frame_duration)? {
                Some(event) => match event {
                    Event::Key(crate::KeyEvent::F(6)) if self.registry.len() > 1 => {
                        let next =
                            (self.registry.active_index().unwrap_or(0) + 1) % self.registry.len();
                        self.registry.set_active(next);
                    }
                    Event::Key(key) => {
                        if let Some(app) = self.registry.active_mut() {
                            if app.handle_key(key) {
                                self.running = false;
                            }
                        }
                    }
                    Event::Mouse(mouse) => {
                        if let Some(app) = self.registry.active_mut() {
                            app.handle_mouse(mouse);
                        }
                    }
                    Event::Resize { width, height } => {
                        if let Some(app) = self.registry.active_mut() {
                            app.handle_resize(width, height);
                        }
                    }
                    Event::Paste(text) => {
                        if let Some(app) = self.registry.active_mut() {
                            app.handle_paste(&text);
                        }
                    }
                },
                None => {}
            }

            // Update the active application.
            if let Some(app) = self.registry.active_mut() {
                app.update();
                if app.wants_exit() {
                    self.running = false;
                }
            }

            // Frame rate limiting.
            let elapsed = start.elapsed();
            if elapsed < self.frame_duration {
                std::thread::sleep(self.frame_duration - elapsed);
            }
        }

        self.stop()
    }

    /// Stop the runtime loop and clean up the terminal.
    pub fn stop(&mut self) -> io::Result<()> {
        self.running = false;
        if let Some(app) = self.registry.active_mut() {
            app.on_deactivate();
        }
        self.renderer.cleanup()?;
        Ok(())
    }
}
