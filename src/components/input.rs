//! Input: single-line text field with an `onKeyPress` handler.

use crate::component::{Component, ComponentId, EventOutcome};
use crate::event::{Event, KeyEventCode};
use crate::layout::{Alignment, BoxModel, Rect};
use crate::state::AppState;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

pub type OnKeyPress = Box<dyn Fn(&mut AppState, &str) + Send + Sync>;

pub struct Input {
    pub id: ComponentId,
    pub value: String,
    pub cursor: usize,
    pub placeholder: String,
    pub on_key_press: Option<OnKeyPress>,
    pub box_model: BoxModel,
    pub focused: bool,
}

impl Input {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: ComponentId::new(id),
            value: String::new(),
            cursor: 0,
            placeholder: String::new(),
            on_key_press: None,
            box_model: BoxModel::none(),
            focused: false,
        }
    }
    pub fn placeholder(mut self, p: impl Into<String>) -> Self {
        self.placeholder = p.into();
        self
    }
    pub fn on_key_press(mut self, f: impl Fn(&mut AppState, &str) + Send + Sync + 'static) -> Self {
        self.on_key_press = Some(Box::new(f));
        self
    }
    pub fn value(&self) -> &str {
        &self.value
    }
}

impl Component for Input {
    fn id(&self) -> ComponentId {
        self.id.clone()
    }
    fn box_model(&self) -> BoxModel {
        self.box_model
    }
    fn wants_focus(&self) -> bool {
        true
    }
    fn render(&self, frame: &mut Frame<'_>, area: Rect, state: &AppState) {
        let style = if self.focused {
            Style::default()
                .bg(Color::Rgb(48, 54, 61))
                .fg(Color::Rgb(201, 209, 217))
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
                .bg(Color::Rgb(33, 38, 45))
                .fg(Color::Rgb(139, 148, 158))
        };
        let block = Block::default().borders(Borders::ALL).border_style(style);
        let inner = self.box_model.inner(area);
        frame.render_widget(block, inner);
        let display = if self.value.is_empty() && !self.placeholder.is_empty() {
            self.placeholder.as_str()
        } else {
            self.value.as_str()
        };
        let text = Paragraph::new(display)
            .style(style)
            .alignment(Alignment::Left);
        frame.render_widget(text, inner);
        let _ = state;
    }
    fn handle_event(&mut self, event: &Event, state: &mut AppState) -> EventOutcome {
        match event {
            Event::Key(key) => {
                if !self.focused {
                    return EventOutcome::Ignored;
                }
                match key.code {
                    KeyEventCode::Char(c) => {
                        self.value.insert(self.cursor, c);
                        self.cursor += 1;
                        if let Some(f) = &self.on_key_press {
                            f(state, &self.value);
                        }
                        return EventOutcome::Consumed;
                    }
                    KeyEventCode::Backspace => {
                        if self.cursor > 0 {
                            self.cursor -= 1;
                            self.value.remove(self.cursor);
                        }
                        if let Some(f) = &self.on_key_press {
                            f(state, &self.value);
                        }
                        return EventOutcome::Consumed;
                    }
                    KeyEventCode::Delete => {
                        if self.cursor < self.value.len() {
                            self.value.remove(self.cursor);
                        }
                        if let Some(f) = &self.on_key_press {
                            f(state, &self.value);
                        }
                        return EventOutcome::Consumed;
                    }
                    KeyEventCode::Left => {
                        if self.cursor > 0 {
                            self.cursor -= 1;
                        }
                        return EventOutcome::Consumed;
                    }
                    KeyEventCode::Right => {
                        if self.cursor < self.value.len() {
                            self.cursor += 1;
                        }
                        return EventOutcome::Consumed;
                    }
                    KeyEventCode::Enter => {
                        if let Some(f) = &self.on_key_press {
                            f(state, &self.value);
                        }
                        return EventOutcome::Consumed;
                    }
                    _ => return EventOutcome::Ignored,
                }
            }
            Event::Mouse(MouseCodeEvent::Press { .. }) => {
                self.focused = true;
                return EventOutcome::Consumed;
            }
            _ => {}
        }
        EventOutcome::Ignored
    }
}

use crate::event::MouseCodeEvent;

impl Default for Input {
    fn default() -> Self {
        Self::new("input")
    }
}
