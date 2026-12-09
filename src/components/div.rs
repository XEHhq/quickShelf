//! Div: a generic layout block with padding/margin/border and styling.

use crate::component::{Component, ComponentId, EventOutcome};
use crate::event::Event;
use crate::layout::{Alignment, BoxModel, Rect};
use crate::state::AppState;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Paragraph};
use ratatui::Frame;

pub struct Div {
    pub id: ComponentId,
    pub box_model: BoxModel,
    pub background: Option<Color>,
    pub text: String,
    pub children: Vec<Box<dyn Component>>,
}

impl Div {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: ComponentId::new(id),
            box_model: BoxModel::none(),
            background: None,
            text: String::new(),
            children: Vec::new(),
        }
    }
    pub fn padding(mut self, p: u16) -> Self {
        self.box_model.padding = p;
        self
    }
    pub fn margin(mut self, m: u16) -> Self {
        self.box_model.margin = m;
        self
    }
    pub fn border(mut self, b: u16) -> Self {
        self.box_model.border = b;
        self
    }
    pub fn background(mut self, c: Color) -> Self {
        self.background = Some(c);
        self
    }
    pub fn text(mut self, t: impl Into<String>) -> Self {
        self.text = t.into();
        self
    }
    pub fn push(&mut self, child: Box<dyn Component>) {
        self.children.push(child);
    }
}

impl Component for Div {
    fn id(&self) -> ComponentId {
        self.id.clone()
    }
    fn box_model(&self) -> BoxModel {
        self.box_model
    }
    fn render(&self, frame: &mut Frame<'_>, area: Rect, state: &AppState) {
        let inner = self.box_model.inner(area);
        let mut style = Style::default();
        if let Some(c) = self.background {
            style = style.bg(c);
        }
        let block = Block::default()
            .border_style(Style::default().fg(Color::Rgb(48, 54, 61)))
            .style(style);
        frame.render_widget(block, inner);
        if !self.text.is_empty() {
            let txt = Paragraph::new(self.text.as_str())
                .alignment(Alignment::Left)
                .style(Style::default().add_modifier(Modifier::BOLD));
            frame.render_widget(txt, inner);
        }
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
}

impl Default for Div {
    fn default() -> Self {
        Self::new("div")
    }
}
