//! Button: pressable control with an `onClick` handler.

use crate::component::{Component, ComponentId, EventOutcome};
use crate::event::{Event, MouseCodeEvent};
use crate::layout::{Alignment, BoxModel, Rect};
use crate::state::AppState;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

pub type OnClick = Box<dyn Fn(&mut AppState) + Send + Sync>;

pub struct Button {
    pub id: ComponentId,
    pub label: String,
    pub on_click: Option<OnClick>,
    pub box_model: BoxModel,
    pub active: bool,
    pub focused: bool,
}

impl Button {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: ComponentId::new(id),
            label: label.into(),
            on_click: None,
            box_model: BoxModel::none(),
            active: false,
            focused: false,
        }
    }
    pub fn on_click(mut self, f: impl Fn(&mut AppState) + Send + Sync + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
    pub fn set_active(&mut self, a: bool) {
        self.active = a;
    }
}

impl Component for Button {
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
        let style = if self.active {
            Style::default()
                .bg(Color::Rgb(35, 134, 54))
                .fg(Color::Rgb(201, 209, 217))
                .add_modifier(Modifier::BOLD)
        } else if self.focused {
            Style::default()
                .bg(Color::Rgb(48, 54, 61))
                .fg(Color::Rgb(201, 209, 217))
        } else {
            Style::default()
                .bg(Color::Rgb(33, 38, 45))
                .fg(Color::Rgb(139, 148, 158))
        };
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(style)
            .style(style);
        let inner = self.box_model.inner(area);
        frame.render_widget(block, inner);
        let text = Paragraph::new(format!(" {} ", self.label))
            .style(style)
            .alignment(Alignment::Center);
        frame.render_widget(text, inner);
        let _ = state;
    }
    fn handle_event(&mut self, event: &Event, state: &mut AppState) -> EventOutcome {
        match event {
            Event::Mouse(MouseCodeEvent::Press { .. }) => {
                let area = self.box_model.frame(Rect {
                    x: 0,
                    y: 0,
                    width: u16::MAX,
                    height: u16::MAX,
                });
                let _ = area;
                // Hit-testing is done by the caller/layout; here any press while focused activates.
                if self.focused {
                    self.active = true;
                    if let Some(f) = &self.on_click {
                        f(state);
                    }
                    self.active = false;
                    return EventOutcome::Consumed;
                }
            }
            Event::Key(key)
                if self.focused
                    && matches!(
                        key.code,
                        crate::event::KeyEventCode::Enter | crate::event::KeyEventCode::Char(' ')
                    ) =>
            {
                if let Some(f) = &self.on_click {
                    f(state);
                }
                return EventOutcome::Consumed;
            }
            _ => {}
        }
        EventOutcome::Ignored
    }
}

impl Default for Button {
    fn default() -> Self {
        Self::new("button", "Button")
    }
}
