//! Panel: a titled region that groups related controls.

use crate::component::{Component, ComponentId, EventOutcome};
use crate::event::Event;
use crate::layout::{BoxModel, Rect};
use crate::state::AppState;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders};
use ratatui::Frame;

pub struct Panel {
    pub id: ComponentId,
    pub title: String,
    pub box_model: BoxModel,
    pub children: Vec<Box<dyn Component>>,
    pub focused: bool,
}

impl Panel {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: ComponentId::new(id),
            title: String::new(),
            box_model: BoxModel::none(),
            children: Vec::new(),
            focused: false,
        }
    }
    pub fn title(mut self, t: impl Into<String>) -> Self {
        self.title = t.into();
        self
    }
    pub fn padding(mut self, p: u16) -> Self {
        self.box_model.padding = p;
        self
    }
    pub fn push(&mut self, child: Box<dyn Component>) {
        self.children.push(child);
    }
}

impl Component for Panel {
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
        let inner = self.box_model.inner(area);
        let style = if self.focused {
            Style::default()
                .fg(Color::Rgb(88, 166, 255))
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Rgb(139, 148, 158))
        };
        let title: Line = if self.title.is_empty() {
            Line::from("")
        } else {
            Line::from(Span::styled(&self.title, style))
        };
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(style)
            .title(title);
        let content = self.box_model.frame(inner);
        frame.render_widget(block, inner);
        for child in &self.children {
            child.render(frame, content, state);
        }
        let _ = state;
    }
    fn handle_event(&mut self, event: &Event, state: &mut AppState) -> EventOutcome {
        for child in &mut self.children {
            if let EventOutcome::Consumed = child.handle_event(event, state) {
                return EventOutcome::Consumed;
            }
        }
        EventOutcome::Ignored
    }
}

impl Default for Panel {
    fn default() -> Self {
        Self::new("panel")
    }
}
