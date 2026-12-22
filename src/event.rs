//! Event model and handler registration.
//!
//! QuickShelf normalizes keyboard and mouse input into `Event` values and lets
//! components and plugins register handlers for `onClick`, `onHover`,
//! `onScroll` and `onKeyPress`. The application loop dispatches events to the
//! focused component, then to all registered handlers.

use crossterm::event::KeyEvent;
use serde::{Deserialize, Serialize};
use std::sync::mpsc::{Receiver, Sender};

/// A normalized input event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    /// A key press (only `KeyEventKind::Press` is surfaced).
    Key(KeyCodeEvent),
    /// A mouse event.
    Mouse(MouseCodeEvent),
    /// Text pasted into the terminal (e.g. dropped file paths).
    Paste(String),
    /// A synthetic application event emitted by a component or plugin.
    Custom(String),
    /// The terminal was resized.
    Resize(u16, u16),
    /// The application should quit.
    Quit,
}

/// A normalized keyboard event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyCodeEvent {
    pub code: KeyEventCode,
    pub modifiers: KeyModifiers,
}

/// A normalized mouse event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MouseCodeEvent {
    Press {
        button: MouseButton,
        column: u16,
        row: u16,
    },
    Release {
        button: MouseButton,
        column: u16,
        row: u16,
    },
    Hold {
        column: u16,
        row: u16,
    },
    Move {
        column: u16,
        row: u16,
    },
    WheelUp {
        column: u16,
        row: u16,
    },
    WheelDown {
        column: u16,
        row: u16,
    },
}

/// Keyboard key code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyEventCode {
    Backspace,
    Enter,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Tab,
    BackTab,
    Delete,
    Insert,
    F(u8),
    Char(char),
    Null,
    Esc,
    Other,
}

/// Keyboard modifiers.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct KeyModifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    #[serde(default)]
    pub super_key: bool,
}

impl KeyModifiers {
    pub fn none() -> Self {
        Self::default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

/// A handler identifier returned when registering a handler.
pub type HandlerId = u64;

/// Kind of event a handler subscribes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HandlerKind {
    KeyPress,
    Click,
    Hover,
    Scroll,
    Any,
}

/// A registered event handler.
pub struct EventHandler {
    pub id: HandlerId,
    pub kind: HandlerKind,
    /// Called with the event; returning `true` stops further propagation.
    pub callback: Box<dyn Fn(&Event) -> bool + Send + Sync>,
}

/// Registry of event handlers keyed by kind.
#[derive(Default)]
pub struct EventRegistry {
    handlers: Vec<EventHandler>,
    next_id: HandlerId,
}

impl EventRegistry {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a handler. Returns its `HandlerId`.
    pub fn register<F>(&mut self, kind: HandlerKind, callback: F) -> HandlerId
    where
        F: Fn(&Event) -> bool + Send + Sync + 'static,
    {
        let id = self.next_id;
        self.next_id += 1;
        self.handlers.push(EventHandler {
            id,
            kind,
            callback: Box::new(callback),
        });
        id
    }

    pub fn remove(&mut self, id: HandlerId) -> bool {
        if let Some(pos) = self.handlers.iter().position(|h| h.id == id) {
            self.handlers.remove(pos);
            true
        } else {
            false
        }
    }

    /// Dispatch an event to matching handlers in registration order. Returns
    /// `true` if any handler consumed the event.
    pub fn dispatch(&self, event: &Event) -> bool {
        let mut consumed = false;
        for handler in &self.handlers {
            let matches = match handler.kind {
                HandlerKind::Any => true,
                HandlerKind::KeyPress => matches!(event, Event::Key(_)),
                HandlerKind::Click => matches!(event, Event::Mouse(MouseCodeEvent::Press { .. })),
                HandlerKind::Hover => matches!(event, Event::Mouse(MouseCodeEvent::Move { .. })),
                HandlerKind::Scroll => {
                    matches!(
                        event,
                        Event::Mouse(
                            MouseCodeEvent::WheelUp { .. } | MouseCodeEvent::WheelDown { .. }
                        )
                    )
                }
            };
            if matches && (handler.callback)(event) {
                consumed = true;
            }
        }
        consumed
    }

    pub fn handlers_for_kind(&self, kind: HandlerKind) -> Vec<HandlerId> {
        self.handlers
            .iter()
            .filter(|h| h.kind == kind || h.kind == HandlerKind::Any)
            .map(|h| h.id)
            .collect()
    }
}

/// Receiver half of the crossterm event channel used by the renderer.
pub struct EventChannel {
    pub rx: Receiver<Event>,
    pub tx: Sender<Event>,
}

impl EventChannel {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        Self { rx, tx }
    }

    pub fn try_recv(&self) -> Option<Event> {
        self.rx.try_recv().ok()
    }
}

impl From<crossterm::event::KeyCode> for KeyEventCode {
    fn from(code: crossterm::event::KeyCode) -> Self {
        use crossterm::event::KeyCode::*;
        match code {
            Backspace => KeyEventCode::Backspace,
            Enter => KeyEventCode::Enter,
            Left => KeyEventCode::Left,
            Right => KeyEventCode::Right,
            Up => KeyEventCode::Up,
            Down => KeyEventCode::Down,
            Home => KeyEventCode::Home,
            End => KeyEventCode::End,
            PageUp => KeyEventCode::PageUp,
            PageDown => KeyEventCode::PageDown,
            Tab => KeyEventCode::Tab,
            BackTab => KeyEventCode::BackTab,
            Delete => KeyEventCode::Delete,
            Insert => KeyEventCode::Insert,
            Esc => KeyEventCode::Esc,
            Null => KeyEventCode::Null,
            Char(c) => KeyEventCode::Char(c),
            F(n) => KeyEventCode::F(n),
            _ => KeyEventCode::Other,
        }
    }
}

impl From<KeyEventCode> for crossterm::event::KeyCode {
    fn from(code: KeyEventCode) -> Self {
        match code {
            KeyEventCode::Backspace => crossterm::event::KeyCode::Backspace,
            KeyEventCode::Enter => crossterm::event::KeyCode::Enter,
            KeyEventCode::Left => crossterm::event::KeyCode::Left,
            KeyEventCode::Right => crossterm::event::KeyCode::Right,
            KeyEventCode::Up => crossterm::event::KeyCode::Up,
            KeyEventCode::Down => crossterm::event::KeyCode::Down,
            KeyEventCode::Home => crossterm::event::KeyCode::Home,
            KeyEventCode::End => crossterm::event::KeyCode::End,
            KeyEventCode::PageUp => crossterm::event::KeyCode::PageUp,
            KeyEventCode::PageDown => crossterm::event::KeyCode::PageDown,
            KeyEventCode::Tab => crossterm::event::KeyCode::Tab,
            KeyEventCode::BackTab => crossterm::event::KeyCode::BackTab,
            KeyEventCode::Delete => crossterm::event::KeyCode::Delete,
            KeyEventCode::Insert => crossterm::event::KeyCode::Insert,
            KeyEventCode::Esc => crossterm::event::KeyCode::Esc,
            KeyEventCode::Null => crossterm::event::KeyCode::Null,
            KeyEventCode::Char(c) => crossterm::event::KeyCode::Char(c),
            KeyEventCode::F(n) => crossterm::event::KeyCode::F(n),
            KeyEventCode::Other => crossterm::event::KeyCode::Null,
        }
    }
}

impl From<crossterm::event::KeyEvent> for KeyCodeEvent {
    fn from(event: KeyEvent) -> Self {
        Self {
            code: event.code.into(),
            modifiers: event.modifiers.into(),
        }
    }
}

impl From<crossterm::event::KeyModifiers> for KeyModifiers {
    fn from(m: crossterm::event::KeyModifiers) -> Self {
        Self {
            shift: m.contains(crossterm::event::KeyModifiers::SHIFT),
            ctrl: m.contains(crossterm::event::KeyModifiers::CONTROL),
            alt: m.contains(crossterm::event::KeyModifiers::ALT),
            super_key: m.contains(crossterm::event::KeyModifiers::SUPER),
        }
    }
}

impl From<KeyModifiers> for crossterm::event::KeyModifiers {
    fn from(m: KeyModifiers) -> Self {
        let mut m_ = crossterm::event::KeyModifiers::NONE;
        if m.shift {
            m_ |= crossterm::event::KeyModifiers::SHIFT;
        }
        if m.ctrl {
            m_ |= crossterm::event::KeyModifiers::CONTROL;
        }
        if m.alt {
            m_ |= crossterm::event::KeyModifiers::ALT;
        }
        if m.super_key {
            m_ |= crossterm::event::KeyModifiers::SUPER;
        }
        m_
    }
}

impl From<MouseButton> for crossterm::event::MouseButton {
    fn from(b: MouseButton) -> Self {
        match b {
            MouseButton::Left => crossterm::event::MouseButton::Left,
            MouseButton::Right => crossterm::event::MouseButton::Right,
            MouseButton::Middle => crossterm::event::MouseButton::Middle,
        }
    }
}

impl From<crossterm::event::MouseButton> for MouseButton {
    fn from(b: crossterm::event::MouseButton) -> Self {
        match b {
            crossterm::event::MouseButton::Left => MouseButton::Left,
            crossterm::event::MouseButton::Right => MouseButton::Right,
            crossterm::event::MouseButton::Middle => MouseButton::Middle,
        }
    }
}

impl From<crossterm::event::MouseEvent> for MouseCodeEvent {
    fn from(m: crossterm::event::MouseEvent) -> Self {
        use crossterm::event::MouseEventKind as K;
        match m.kind {
            K::Down(b) => MouseCodeEvent::Press {
                button: b.into(),
                column: m.column,
                row: m.row,
            },
            K::Up(b) => MouseCodeEvent::Release {
                button: b.into(),
                column: m.column,
                row: m.row,
            },
            K::Drag(_b) => MouseCodeEvent::Hold {
                column: m.column,
                row: m.row,
            },
            K::Moved => MouseCodeEvent::Move {
                column: m.column,
                row: m.row,
            },
            K::ScrollDown => MouseCodeEvent::WheelDown {
                column: m.column,
                row: m.row,
            },
            K::ScrollUp => MouseCodeEvent::WheelUp {
                column: m.column,
                row: m.row,
            },
            _ => MouseCodeEvent::Move {
                column: m.column,
                row: m.row,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_dispatch_consumes() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Arc;
        let mut reg = EventRegistry::new();
        let called = Arc::new(AtomicBool::new(false));
        let called_clone = called.clone();
        reg.register(HandlerKind::KeyPress, move |_| {
            called_clone.store(true, Ordering::SeqCst);
            true
        });
        reg.register(HandlerKind::KeyPress, |_| false);
        let ev = Event::Key(KeyCodeEvent {
            code: KeyEventCode::Char('q'),
            modifiers: KeyModifiers::none(),
        });
        assert!(reg.dispatch(&ev));
        assert!(called.load(Ordering::SeqCst));
    }
}
