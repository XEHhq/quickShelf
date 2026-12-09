//! Container: a bordered, titled box that lays out child components.

use crate::component::{Component, ComponentId, EventOutcome};
use crate::event::Event;
use crate::layout::{BoxModel, Rect};
use crate::state::AppState;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders};
use ratatui::Frame;

pub struct Container {
    pub id: ComponentId,
    pub title: String,
    pub border: bool,
    pub box_model: BoxModel,
    pub children: Vec<Box<dyn Component>>,
    pub focus: bool,
}

impl Container {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: ComponentId::new(id),
            title: String::new(),
            border: true,
            box_model: BoxModel::none(),
            children: Vec::new(),
            focus: false,
        }
    }
    pub fn title(mut self, t: impl Into<String>) -> Self {
        self.title = t.into();
        self
    }
    pub fn border(mut self, b: bool) -> Self {
        self.border = b;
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

impl Component for Container {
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
        let title: Line = if self.title.is_empty() {
            Line::from("")
        } else {
            Line::from(Span::styled(
                &self.title,
                Style::default().add_modifier(Modifier::BOLD),
            ))
        };
        let block = Block::default()
            .borders(if self.border {
                Borders::ALL
            } else {
                Borders::NONE
            })
            .border_style(Style::default().fg(Color::Rgb(48, 54, 61)))
            .title(title);
        frame.render_widget(block, inner);
        let content = self.box_model.frame(inner);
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
    fn preferred_size(&self, _state: &AppState) -> Option<(u16, u16)> {
        None
    }
}

impl Default for Container {
    fn default() -> Self {
        Self::new("container")
    }
}
