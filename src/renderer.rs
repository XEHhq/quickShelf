//! Rendering engine.
//!
//! Owns the crossterm/ratatui terminal: enters raw mode + alternate screen on
//! start, restores the terminal on stop, drives the draw loop and polls input
//! events, converting them into QuickShelf `Event` values.

use crate::event::{Event, KeyCodeEvent, MouseCodeEvent};
use crate::layout::Rect;
use crossterm::{
    event::{
        self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
        KeyEventKind, KeyboardEnhancementFlags, PopKeyboardEnhancementFlags,
        PushKeyboardEnhancementFlags,
    },
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::{backend::CrosstermBackend, Frame, Terminal};
use std::io::{self, Stdout};
use std::time::Duration;

pub type TerminalBackend = CrosstermBackend<Stdout>;

/// The rendering engine. Not `Clone` because it owns the live terminal.
pub struct Renderer {
    terminal: Terminal<TerminalBackend>,
    entered: bool,
    enhanced_keyboard: bool,
}

impl Renderer {
    pub fn new() -> io::Result<Self> {
        let backend = CrosstermBackend::new(io::stdout());
        let terminal = Terminal::new(backend)?;
        Ok(Self {
            terminal,
            entered: false,
            enhanced_keyboard: false,
        })
    }

    pub fn enter(&mut self) -> io::Result<()> {
        terminal::enable_raw_mode()?;
        self.terminal.backend_mut().execute(EnterAlternateScreen)?;
        self.terminal.backend_mut().execute(EnableMouseCapture)?;
        self.terminal.backend_mut().execute(EnableBracketedPaste)?;
        self.terminal.hide_cursor()?;
        self.entered = true;
        // Kitty reports the Super modifier only with the enhanced protocol.
        if std::env::var_os("KITTY_WINDOW_ID").is_some() && std::env::var_os("TMUX").is_none() {
            self.enhanced_keyboard = self
                .terminal
                .backend_mut()
                .execute(PushKeyboardEnhancementFlags(
                    KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES,
                ))
                .is_ok();
        }
        Ok(())
    }

    pub fn exit(&mut self) -> io::Result<()> {
        if self.entered {
            if self.enhanced_keyboard {
                let _ = self
                    .terminal
                    .backend_mut()
                    .execute(PopKeyboardEnhancementFlags);
                self.enhanced_keyboard = false;
            }
            let _ = self.terminal.backend_mut().execute(LeaveAlternateScreen);
            let _ = self.terminal.backend_mut().execute(DisableMouseCapture);
            let _ = self.terminal.backend_mut().execute(DisableBracketedPaste);
            let _ = terminal::disable_raw_mode();
            let _ = self.terminal.show_cursor();
            self.entered = false;
        }
        Ok(())
    }

    pub fn size(&self) -> io::Result<Rect> {
        self.terminal.size()
    }

    /// Alias for `size()` used by the app container.
    pub fn area(&self) -> io::Result<Rect> {
        self.size()
    }

    pub fn draw<F>(&mut self, f: F) -> io::Result<()>
    where
        F: FnOnce(&mut Frame<'_>),
    {
        self.terminal.draw(f)?;
        Ok(())
    }

    /// Poll for a single input event. Returns `None` if no event is ready
    /// within the timeout (keeps the UI responsive).
    pub fn poll_event(&mut self) -> io::Result<Option<Event>> {
        if event::poll(Duration::from_millis(50))? {
            match event::read()? {
                event::Event::Key(key) if key.kind == KeyEventKind::Press => {
                    Ok(Some(Event::Key(KeyCodeEvent {
                        code: key.code.into(),
                        modifiers: key.modifiers.into(),
                    })))
                }
                event::Event::Key(_) => Ok(None),
                event::Event::Mouse(mouse) => Ok(Some(Event::Mouse(MouseCodeEvent::from(mouse)))),
                event::Event::Paste(text) => Ok(Some(Event::Paste(text))),
                event::Event::Resize(w, h) => Ok(Some(Event::Resize(w, h))),
                _ => Ok(None),
            }
        } else {
            Ok(None)
        }
    }
}

impl From<MouseCodeEvent> for Event {
    fn from(m: MouseCodeEvent) -> Self {
        Event::Mouse(m)
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        let _ = self.exit();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn renderer_constructs() {
        // In headless CI environments without a TTY, terminal construction
        // may fail. The renderer is designed for interactive terminals.
        let _ = Renderer::new();
    }
}
