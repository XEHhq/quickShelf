//! Mouse and keyboard event handling with focus management.
//!
//! QuickShelf treats mouse and keyboard as first-class, parity interaction
//! methods. Components register handlers for the events they care about.

use crossterm::event::{KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind};

/// A normalized keyboard event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyEvent {
    Char(char),
    Enter,
    Esc,
    Tab,
    BackTab,
    Backspace,
    Delete,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    F(u8),
    Ctrl(char),
    Alt(char),
    Shift(char),
    Unknown,
}

impl KeyEvent {
    pub fn from_crossterm(event: crossterm::event::KeyEvent) -> Self {
        if event.kind != KeyEventKind::Press {
            return KeyEvent::Unknown;
        }
        match (event.code, event.modifiers) {
            (KeyCode::Char(c), KeyModifiers::CONTROL) => KeyEvent::Ctrl(c.to_ascii_lowercase()),
            (KeyCode::Char(c), KeyModifiers::ALT) => KeyEvent::Alt(c),
            (KeyCode::Char(c), KeyModifiers::SHIFT) => KeyEvent::Shift(c),
            (KeyCode::Char(c), _) => KeyEvent::Char(c),
            (KeyCode::Enter, _) => KeyEvent::Enter,
            (KeyCode::Esc, _) => KeyEvent::Esc,
            (KeyCode::BackTab, _) | (KeyCode::Tab, KeyModifiers::SHIFT) => KeyEvent::BackTab,
            (KeyCode::Tab, _) => KeyEvent::Tab,
            (KeyCode::Backspace, _) => KeyEvent::Backspace,
            (KeyCode::Delete, _) => KeyEvent::Delete,
            (KeyCode::Up, _) => KeyEvent::Up,
            (KeyCode::Down, _) => KeyEvent::Down,
            (KeyCode::Left, _) => KeyEvent::Left,
            (KeyCode::Right, _) => KeyEvent::Right,
            (KeyCode::Home, _) => KeyEvent::Home,
            (KeyCode::End, _) => KeyEvent::End,
            (KeyCode::PageUp, _) => KeyEvent::PageUp,
            (KeyCode::PageDown, _) => KeyEvent::PageDown,
            (KeyCode::F(n), _) => KeyEvent::F(n),
            _ => KeyEvent::Unknown,
        }
    }
}

/// A normalized mouse event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseEvent {
    LeftClick { x: u16, y: u16 },
    LeftDrag { x: u16, y: u16 },
    LeftRelease { x: u16, y: u16 },
    RightClick { x: u16, y: u16 },
    MiddleClick { x: u16, y: u16 },
    ScrollUp { x: u16, y: u16 },
    ScrollDown { x: u16, y: u16 },
    Move { x: u16, y: u16 },
}

impl MouseEvent {
    pub fn position(self) -> (u16, u16) {
        match self {
            Self::LeftClick { x, y }
            | Self::LeftDrag { x, y }
            | Self::LeftRelease { x, y }
            | Self::RightClick { x, y }
            | Self::MiddleClick { x, y }
            | Self::ScrollUp { x, y }
            | Self::ScrollDown { x, y }
            | Self::Move { x, y } => (x, y),
        }
    }
    pub fn from_crossterm(event: crossterm::event::MouseEvent) -> Self {
        match event.kind {
            MouseEventKind::Down(MouseButton::Left) => MouseEvent::LeftClick {
                x: event.column,
                y: event.row,
            },
            MouseEventKind::Drag(MouseButton::Left) => MouseEvent::LeftDrag {
                x: event.column,
                y: event.row,
            },
            MouseEventKind::Up(MouseButton::Left) => MouseEvent::LeftRelease {
                x: event.column,
                y: event.row,
            },
            MouseEventKind::Down(MouseButton::Right) => MouseEvent::RightClick {
                x: event.column,
                y: event.row,
            },
            MouseEventKind::Down(MouseButton::Middle) => MouseEvent::MiddleClick {
                x: event.column,
                y: event.row,
            },
            MouseEventKind::ScrollUp => MouseEvent::ScrollUp {
                x: event.column,
                y: event.row,
            },
            MouseEventKind::ScrollDown => MouseEvent::ScrollDown {
                x: event.column,
                y: event.row,
            },
            MouseEventKind::Moved => MouseEvent::Move {
                x: event.column,
                y: event.row,
            },
            _ => MouseEvent::Move {
                x: event.column,
                y: event.row,
            },
        }
    }
}

/// A unified event delivered to components.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Key(KeyEvent),
    Mouse(MouseEvent),
    /// The terminal was resized to the given dimensions.
    Resize {
        width: u16,
        height: u16,
    },
    /// Bracketed-paste text (drag-and-drop paths).
    Paste(String),
}

/// A handler closure attached to a component event.
pub type EventHandler = Box<dyn FnMut(Event) + Send + Sync>;

/// Focus management for a tree of components.
#[derive(Debug, Clone, Copy, Default)]
pub struct FocusManager {
    focused: Option<usize>,
}

impl FocusManager {
    pub fn new() -> Self {
        Self { focused: None }
    }

    pub fn focused(&self) -> Option<usize> {
        self.focused
    }

    pub fn set_focus(&mut self, index: usize) {
        self.focused = Some(index);
    }

    pub fn clear_focus(&mut self) {
        self.focused = None;
    }

    /// Move focus to the next focusable index, wrapping around.
    pub fn focus_next(&mut self, count: usize) -> Option<usize> {
        if count == 0 {
            self.focused = None;
            return None;
        }
        let next = match self.focused {
            Some(i) => (i + 1) % count,
            None => 0,
        };
        self.focused = Some(next);
        self.focused
    }

    /// Move focus to the previous focusable index, wrapping around.
    pub fn focus_previous(&mut self, count: usize) -> Option<usize> {
        if count == 0 {
            self.focused = None;
            return None;
        }
        let next = match self.focused {
            Some(i) if i == 0 => count - 1,
            Some(i) => i - 1,
            None => count - 1,
        };
        self.focused = Some(next);
        self.focused
    }
}
