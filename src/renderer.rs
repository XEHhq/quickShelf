//! Terminal rendering engine.
//!
//! Wraps the ratatui terminal and crossterm backend, handling the alternate
//! screen, mouse capture, bracketed paste, and resize events. Applications
//! draw through [`Renderer`].

use crate::event::{Event, KeyEvent, MouseEvent};
use crate::theme::Theme;
use crossterm::{
    event::{
        self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
        Event as CEvent,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame, Terminal,
};
use std::io::{self, Stdout};

/// The rendering engine. Owns the terminal and exposes a `Frame` to the
/// active application each frame.
pub struct Renderer {
    terminal: Terminal<CrosstermBackend<Stdout>>,
    theme: Theme,
    initialized: bool,
}

impl Renderer {
    /// Create a new renderer bound to stdout.
    pub fn new(theme: Theme) -> io::Result<Self> {
        let stdout = io::stdout();
        let backend = CrosstermBackend::new(stdout);
        let terminal = Terminal::new(backend)?;
        Ok(Self {
            terminal,
            theme,
            initialized: false,
        })
    }

    /// Initialize the terminal (alternate screen, mouse, bracketed paste).
    pub fn init(&mut self) -> io::Result<()> {
        self.init_with_options(true, true)
    }

    pub fn init_with_options(&mut self, mouse: bool, paste: bool) -> io::Result<()> {
        enable_raw_mode()?;
        self.initialized = true;
        execute!(self.terminal.backend_mut(), EnterAlternateScreen)?;
        if mouse {
            execute!(self.terminal.backend_mut(), EnableMouseCapture)?;
        }
        if paste {
            execute!(self.terminal.backend_mut(), EnableBracketedPaste)?;
        }
        self.terminal.hide_cursor()?;
        Ok(())
    }

    /// Clean up and restore the terminal.
    pub fn cleanup(&mut self) -> io::Result<()> {
        if !self.initialized {
            return Ok(());
        }
        execute!(
            self.terminal.backend_mut(),
            LeaveAlternateScreen,
            DisableMouseCapture,
            DisableBracketedPaste
        )?;
        disable_raw_mode()?;
        self.terminal.show_cursor()?;
        self.initialized = false;
        Ok(())
    }

    /// Draw one frame, invoking `f` with a `Frame` and the full terminal area.
    pub fn draw<F>(&mut self, f: F) -> io::Result<()>
    where
        F: FnOnce(&mut Frame, Rect),
    {
        self.terminal.draw(|frame| {
            let area = frame.area();
            f(frame, area)
        })?;
        Ok(())
    }

    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    pub fn theme_mut(&mut self) -> &mut Theme {
        &mut self.theme
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    /// Get the current terminal size.
    pub fn size(&self) -> io::Result<Rect> {
        let sz = self.terminal.size()?;
        Ok(Rect {
            x: 0,
            y: 0,
            width: sz.width,
            height: sz.height,
        })
    }

    /// Render a centered message box (useful for modals/notifications).
    pub fn render_message(frame: &mut Frame, area: Rect, theme: &Theme, message: &str) {
        let rect = centered_rect(60, 15, area);
        frame.render_widget(Clear, rect);
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.accent))
            .style(Style::default().bg(theme.background).fg(theme.foreground));
        frame.render_widget(block, rect);
        let inner = rect.inner(ratatui::layout::Margin {
            vertical: 1,
            horizontal: 1,
        });
        let para = Paragraph::new(Span::styled(message, Style::default().fg(theme.foreground)))
            .alignment(ratatui::layout::Alignment::Center)
            .wrap(Wrap { trim: true });
        frame.render_widget(para, inner);
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        let _ = self.cleanup();
    }
}

/// Center a rect within an area by percentage.
pub fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vertical = ratatui::layout::Layout::default()
        .direction(ratatui::layout::Direction::Vertical)
        .constraints([
            ratatui::layout::Constraint::Percentage((100 - percent_y) / 2),
            ratatui::layout::Constraint::Percentage(percent_y),
            ratatui::layout::Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);
    ratatui::layout::Layout::default()
        .direction(ratatui::layout::Direction::Horizontal)
        .constraints([
            ratatui::layout::Constraint::Percentage((100 - percent_x) / 2),
            ratatui::layout::Constraint::Percentage(percent_x),
            ratatui::layout::Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}

/// Poll for the next crossterm event, translating it into a QuickShelf event.
pub fn poll_event(timeout: std::time::Duration) -> io::Result<Option<Event>> {
    if event::poll(timeout)? {
        match event::read()? {
            CEvent::Key(key) => {
                let ke = KeyEvent::from_crossterm(key);
                if ke == KeyEvent::Unknown {
                    Ok(None)
                } else {
                    Ok(Some(Event::Key(ke)))
                }
            }
            CEvent::Mouse(mouse) => Ok(Some(Event::Mouse(MouseEvent::from_crossterm(mouse)))),
            CEvent::Resize(w, h) => Ok(Some(Event::Resize {
                width: w,
                height: h,
            })),
            CEvent::Paste(text) => Ok(Some(Event::Paste(text))),
            _ => Ok(None),
        }
    } else {
        Ok(None)
    }
}
