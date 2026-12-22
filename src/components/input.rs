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
        let area = self.box_model.inner(area);
        let inner = block.inner(area);
        frame.render_widget(block, area);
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
        if matches!(event, Event::Mouse(MouseCodeEvent::Press { .. })) {
            self.focused = true;
            return EventOutcome::Consumed;
        }
        if !self.focused {
            return EventOutcome::Ignored;
        }

        // The cursor is a byte offset. Clamp offsets set by callers to a valid
        // boundary before editing UTF-8 text.
        self.cursor = self.cursor.min(self.value.len());
        while !self.value.is_char_boundary(self.cursor) {
            self.cursor -= 1;
        }
        let previous = self.value[..self.cursor]
            .char_indices()
            .next_back()
            .map(|(i, _)| i);
        let next = self.value[self.cursor..].chars().next().map(char::len_utf8);
        match event {
            Event::Key(key) => match key.code {
                KeyEventCode::Char(c)
                    if !key.modifiers.ctrl && !key.modifiers.alt && !key.modifiers.super_key =>
                {
                    self.value.insert(self.cursor, c);
                    self.cursor += c.len_utf8();
                }
                KeyEventCode::Backspace => {
                    if let Some(start) = previous {
                        self.value.drain(start..self.cursor);
                        self.cursor = start;
                    }
                }
                KeyEventCode::Delete => {
                    if next.is_some() {
                        self.value.remove(self.cursor);
                    }
                }
                KeyEventCode::Left => self.cursor = previous.unwrap_or(0),
                KeyEventCode::Right => self.cursor += next.unwrap_or(0),
                KeyEventCode::Home => self.cursor = 0,
                KeyEventCode::End => self.cursor = self.value.len(),
                KeyEventCode::Enter => {}
                _ => return EventOutcome::Ignored,
            },
            Event::Paste(text) => {
                let text = text.lines().collect::<Vec<_>>().join(" ");
                self.value.insert_str(self.cursor, &text);
                self.cursor += text.len();
            }
            _ => return EventOutcome::Ignored,
        }
        if let Some(f) = &self.on_key_press {
            f(state, &self.value);
        }
        EventOutcome::Consumed
    }
}

use crate::event::MouseCodeEvent;

impl Default for Input {
    fn default() -> Self {
        Self::new("input")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::{KeyCodeEvent, KeyModifiers};

    #[test]
    fn edits_and_pastes_unicode_at_character_boundaries() {
        let mut input = Input::new("test");
        input.focused = true;
        let mut state = AppState::new();
        assert_eq!(
            input.handle_event(&Event::Paste("日本語".into()), &mut state),
            EventOutcome::Consumed,
        );
        for code in [
            KeyEventCode::Left,
            KeyEventCode::Backspace,
            KeyEventCode::Char('é'),
        ] {
            input.handle_event(
                &Event::Key(KeyCodeEvent {
                    code,
                    modifiers: KeyModifiers::none(),
                }),
                &mut state,
            );
        }
        assert_eq!(input.value(), "日é語");
        assert_eq!(input.cursor, "日é".len());
    }
}
