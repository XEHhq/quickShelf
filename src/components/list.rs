//! List: scrollable, selectable list of items with `onKeyPress` navigation.

use crate::component::{Component, ComponentId, EventOutcome};
use crate::event::{Event, KeyEventCode, MouseCodeEvent};
use crate::layout::{BoxModel, Rect};
use crate::state::AppState;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Borders, List as RatList, ListItem, ListState};
use ratatui::Frame;

pub type OnSelect = Box<dyn Fn(&mut AppState, usize, &str) + Send + Sync>;

pub struct List {
    pub id: ComponentId,
    pub items: Vec<String>,
    pub selected: usize,
    pub scroll: usize,
    pub on_select: Option<OnSelect>,
    pub box_model: BoxModel,
    pub focused: bool,
}

impl List {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: ComponentId::new(id),
            items: Vec::new(),
            selected: 0,
            scroll: 0,
            on_select: None,
            box_model: BoxModel::none(),
            focused: false,
        }
    }
    pub fn items(mut self, items: Vec<String>) -> Self {
        self.items = items;
        self.selected = self.selected.min(self.items.len().saturating_sub(1));
        self
    }
    pub fn with_items(mut self, items: &[&str]) -> Self {
        self.items = items.iter().map(|s| (*s).to_string()).collect();
        self.selected = self.selected.min(self.items.len().saturating_sub(1));
        self
    }
    pub fn on_select(
        mut self,
        f: impl Fn(&mut AppState, usize, &str) + Send + Sync + 'static,
    ) -> Self {
        self.on_select = Some(Box::new(f));
        self
    }
    pub fn selected_item(&self) -> Option<&str> {
        self.items.get(self.selected).map(|s| s.as_str())
    }
}

impl Component for List {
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
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Rgb(48, 54, 61)));
        let items: Vec<ListItem> = self
            .items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                let selected = self.focused && i == self.selected;
                let style = if selected {
                    Style::default()
                        .bg(Color::Rgb(35, 134, 54))
                        .fg(Color::Rgb(201, 209, 217))
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                        .bg(Color::Rgb(33, 38, 45))
                        .fg(Color::Rgb(139, 148, 158))
                };
                ListItem::new(format!("  {}", item)).style(style)
            })
            .collect();
        let list = RatList::new(items).block(block);
        let mut list_state = ListState::default();
        list_state.select(Some(self.selected));
        let content = self.box_model.frame(inner);
        frame.render_stateful_widget(list, content, &mut list_state);
        let _ = state;
    }
    fn handle_event(&mut self, event: &Event, state: &mut AppState) -> EventOutcome {
        if !self.focused {
            return EventOutcome::Ignored;
        }
        match event {
            Event::Key(key) => match key.code {
                KeyEventCode::Up | KeyEventCode::Char('k') => {
                    if self.selected > 0 {
                        self.selected -= 1;
                    }
                    return EventOutcome::Consumed;
                }
                KeyEventCode::Down | KeyEventCode::Char('j') => {
                    if self.selected < self.items.len().saturating_sub(1) {
                        self.selected += 1;
                    }
                    return EventOutcome::Consumed;
                }
                KeyEventCode::Enter | KeyEventCode::Char(' ') => {
                    if let Some(label) = self.selected_item() {
                        if let Some(f) = &self.on_select {
                            f(state, self.selected, label);
                        }
                    }
                    return EventOutcome::Consumed;
                }
                _ => return EventOutcome::Ignored,
            },
            Event::Mouse(MouseCodeEvent::Press { row, .. }) => {
                // very rough hit test: row within content area selects
                if *row > 0 && (*row as usize) < self.items.len() {
                    self.selected = *row as usize;
                    if let Some(label) = self.selected_item() {
                        if let Some(f) = &self.on_select {
                            f(state, self.selected, label);
                        }
                    }
                    return EventOutcome::Consumed;
                }
            }
            Event::Mouse(MouseCodeEvent::WheelDown { .. }) => {
                if self.selected < self.items.len().saturating_sub(1) {
                    self.selected += 1;
                }
                return EventOutcome::Consumed;
            }
            Event::Mouse(MouseCodeEvent::WheelUp { .. }) => {
                if self.selected > 0 {
                    self.selected -= 1;
                }
                return EventOutcome::Consumed;
            }
            _ => {}
        }
        EventOutcome::Ignored
    }
}

impl Default for List {
    fn default() -> Self {
        Self::new("list")
    }
}
