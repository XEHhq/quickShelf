//! Component-based UI system.
//!
//! Developers construct interfaces from composable, reusable components:
//! containers, divs, buttons, text, inputs, lists, scrollable areas, and
//! panels. Each component renders itself, handles input, and can expose
//! event handlers (`on_click`, `on_hover`, `on_focus`, `on_blur`,
//! `on_right_click`) that application code attaches.

use crate::event::{Event, FocusManager, KeyEvent, MouseEvent};
use crate::layout::{Constraint, Direction, Layout, Padding};
use crate::theme::Theme;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List as RtList, ListItem, Paragraph, Wrap},
    Frame,
};
use std::any::Any;
use std::collections::HashMap;

/// Result type for component operations.
pub type ComponentResult<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

/// A widget that can render itself, handle input, and expose event handlers.
pub trait Component: std::any::Any + Send + Sync {
    /// Unique name of this component.
    fn name(&self) -> &'static str;

    /// Render the component into the given area.
    fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme);

    /// Handle a keyboard event. Return true if the event was consumed.
    fn handle_key(&mut self, key: KeyEvent) -> bool {
        let _ = key;
        false
    }

    /// Handle a mouse event. Return true if the event was consumed.
    fn handle_mouse(&mut self, event: MouseEvent) -> bool {
        let _ = event;
        false
    }

    /// Handle a unified event (key, mouse, or resize).
    fn handle_event(&mut self, event: Event) -> bool {
        match event {
            Event::Key(k) => self.handle_key(k),
            Event::Mouse(m) => self.handle_mouse(m),
            Event::Resize { .. } => false,
            Event::Paste(_) => false,
        }
    }

    /// Move within a composite, returning false at its traversal boundary.
    fn traverse(&mut self, _reverse: bool) -> bool {
        false
    }
    fn pointer_leave(&mut self) {}

    /// Called when the component gains focus.
    fn focus(&mut self) {}

    /// Called when the component loses focus.
    fn blur(&mut self) {}

    /// Whether the component can receive focus.
    fn focusable(&self) -> bool {
        false
    }

    /// Set an arbitrary event handler by name (e.g. "click", "hover").
    fn set_handler(&mut self, _event: &str, _handler: Box<dyn FnMut(Event) + Send + Sync>) {
        let _ = _event;
        let _ = _handler;
    }

    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

/// A container that holds child components and lays them out.
pub struct Container {
    pub name: &'static str,
    pub layout: Layout,
    pub padding: Padding,
    pub children: Vec<Box<dyn Component>>,
    pub focus_index: Option<usize>,
    child_areas: Vec<Rect>,
    pub block: Option<Block<'static>>,
    pub border: bool,
}

impl Container {
    pub fn vertical(name: &'static str) -> Self {
        Self {
            name,
            layout: Layout::vertical(vec![]),
            padding: Padding::default(),
            children: Vec::new(),
            focus_index: None,
            child_areas: Vec::new(),
            block: None,
            border: false,
        }
    }

    pub fn horizontal(name: &'static str) -> Self {
        Self {
            name,
            layout: Layout::horizontal(vec![]),
            padding: Padding::default(),
            children: Vec::new(),
            focus_index: None,
            child_areas: Vec::new(),
            block: None,
            border: false,
        }
    }

    pub fn add_child(&mut self, child: Box<dyn Component>) {
        let focusable = child.focusable();
        let len = self.children.len();
        self.children.push(child);
        if self.focus_index.is_none() && focusable {
            self.focus_index = Some(len);
            self.children[len].focus();
        }
    }

    pub fn block(mut self, block: Block<'static>) -> Self {
        self.block = Some(block);
        self
    }

    pub fn padding(mut self, pad: Padding) -> Self {
        self.padding = pad;
        self
    }

    pub fn layout(mut self, layout: Layout) -> Self {
        self.layout = layout;
        self
    }

    pub fn border(mut self, enabled: bool) -> Self {
        self.border = enabled;
        self
    }

    pub fn focus_next(&mut self) {
        let focusable: Vec<usize> = self
            .children
            .iter()
            .enumerate()
            .filter(|(_, c)| c.focusable())
            .map(|(i, _)| i)
            .collect();
        if focusable.is_empty() {
            return;
        }
        let current = self.focus_index.unwrap_or(0);
        let pos = focusable.iter().position(|&i| i == current).unwrap_or(0);
        let next = focusable[(pos + 1) % focusable.len()];
        if let Some(idx) = self.focus_index {
            self.children[idx].blur();
        }
        self.focus_index = Some(next);
        self.children[next].focus();
    }

    pub fn focus_previous(&mut self) {
        let focusable: Vec<usize> = self
            .children
            .iter()
            .enumerate()
            .filter(|(_, c)| c.focusable())
            .map(|(i, _)| i)
            .collect();
        if focusable.is_empty() {
            return;
        }
        let current = self.focus_index.unwrap_or(0);
        let pos = focusable.iter().position(|&i| i == current).unwrap_or(0);
        let prev = if pos == 0 {
            focusable[focusable.len() - 1]
        } else {
            focusable[pos - 1]
        };
        if let Some(idx) = self.focus_index {
            self.children[idx].blur();
        }
        self.focus_index = Some(prev);
        self.children[prev].focus();
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let inner = match &self.block {
            Some(block) => {
                frame.render_widget(block, area);
                area.inner(ratatui::layout::Margin {
                    vertical: 1,
                    horizontal: 1,
                })
            }
            None if self.border => {
                let block = Block::bordered();
                let inner = block.inner(area);
                frame.render_widget(block, area);
                inner
            }
            None => area,
        };

        let padded = crate::layout::pad_rect(inner, self.padding);

        let mut layout = self.layout.clone();
        layout
            .constraints
            .resize(self.children.len(), Constraint::Ratio(1));
        self.child_areas = layout.split(padded);
        let areas = &self.child_areas;
        for (i, child) in self.children.iter_mut().enumerate() {
            let child_area = areas.get(i).copied().unwrap_or(Rect::default());
            child.render(frame, child_area, theme);
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        if matches!(key, KeyEvent::Tab | KeyEvent::BackTab) {
            let reverse = key == KeyEvent::BackTab;
            if !self.traverse(reverse) {
                if reverse {
                    self.focus_previous()
                } else {
                    self.focus_next()
                }
            }
            return true;
        }
        if let Some(child) = self.focused_child_mut() {
            if child.handle_key(key) {
                return true;
            }
        }
        match key {
            KeyEvent::Char('j') | KeyEvent::Down => {
                self.focus_next();
                true
            }
            KeyEvent::Char('k') | KeyEvent::Up => {
                self.focus_previous();
                true
            }
            KeyEvent::BackTab => {
                self.focus_previous();
                true
            }
            KeyEvent::Tab => {
                self.focus_next();
                true
            }
            _ => false,
        }
    }

    pub fn handle_mouse(&mut self, event: MouseEvent) -> bool {
        let (x, y) = event.position();
        if matches!(event, MouseEvent::Move { .. }) {
            for (child, area) in self.children.iter_mut().zip(&self.child_areas) {
                if !area.contains((x, y).into()) {
                    child.pointer_leave();
                }
            }
        }
        if let Some(i) = self
            .child_areas
            .iter()
            .position(|area| area.contains((x, y).into()))
        {
            if matches!(
                event,
                MouseEvent::LeftClick { .. } | MouseEvent::RightClick { .. }
            ) && self.children[i].focusable()
                && self.focus_index != Some(i)
            {
                if let Some(old) = self.focus_index {
                    self.children[old].blur();
                }
                self.focus_index = Some(i);
                self.children[i].focus();
            }
            return self.children[i].handle_mouse(event);
        }
        false
    }

    fn focused_child(&self) -> Option<&dyn Component> {
        self.focus_index
            .and_then(|i| self.children.get(i))
            .map(|c| c.as_ref())
    }

    fn focused_child_mut(&mut self) -> Option<&mut dyn Component> {
        let idx = self.focus_index?;
        self.children.get_mut(idx).map(|c| c.as_mut())
    }
}

impl Default for Container {
    fn default() -> Self {
        Self::vertical("container")
    }
}

impl Component for Container {
    fn name(&self) -> &'static str {
        self.name
    }

    fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme) {
        Container::render(self, frame, area, theme);
    }

    fn handle_key(&mut self, key: KeyEvent) -> bool {
        Container::handle_key(self, key)
    }

    fn handle_mouse(&mut self, event: MouseEvent) -> bool {
        Container::handle_mouse(self, event)
    }

    fn traverse(&mut self, reverse: bool) -> bool {
        let Some(i) = self.focus_index else {
            return false;
        };
        if self.children[i].traverse(reverse) {
            return true;
        }
        let next = if reverse {
            (0..i).rev().find(|n| self.children[*n].focusable())
        } else {
            ((i + 1)..self.children.len()).find(|n| self.children[*n].focusable())
        };
        if let Some(next) = next {
            self.children[i].blur();
            self.focus_index = Some(next);
            self.children[next].focus();
            true
        } else {
            false
        }
    }
    fn focus(&mut self) {
        if let Some(i) = self.focus_index {
            self.children[i].focus();
        }
    }
    fn blur(&mut self) {
        if let Some(i) = self.focus_index {
            self.children[i].blur();
        }
        self.focus_index = self.children.iter().position(|c| c.focusable());
    }
    fn focusable(&self) -> bool {
        self.children.iter().any(|c| c.focusable())
    }
    fn pointer_leave(&mut self) {
        for child in &mut self.children {
            child.pointer_leave();
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// A plain layout element (div) that groups children without a border.
pub struct Div(Container);
impl Div {
    pub fn vertical(name: &'static str) -> Self {
        Self(Container::vertical(name))
    }
    pub fn horizontal(name: &'static str) -> Self {
        Self(Container::horizontal(name))
    }
    pub fn layout(mut self, layout: Layout) -> Self {
        self.0.layout = layout;
        self
    }
    pub fn padding(mut self, padding: Padding) -> Self {
        self.0.padding = padding;
        self
    }
}
impl std::ops::Deref for Div {
    type Target = Container;
    fn deref(&self) -> &Container {
        &self.0
    }
}
impl std::ops::DerefMut for Div {
    fn deref_mut(&mut self) -> &mut Container {
        &mut self.0
    }
}
impl Component for Div {
    fn name(&self) -> &'static str {
        self.0.name
    }
    fn render(&mut self, f: &mut Frame, area: Rect, theme: &Theme) {
        self.0.render(f, area, theme)
    }
    fn handle_key(&mut self, key: KeyEvent) -> bool {
        self.0.handle_key(key)
    }
    fn handle_mouse(&mut self, event: MouseEvent) -> bool {
        self.0.handle_mouse(event)
    }
    fn focusable(&self) -> bool {
        self.0.focusable()
    }
    fn focus(&mut self) {
        self.0.focus();
    }
    fn blur(&mut self) {
        self.0.blur();
    }
    fn traverse(&mut self, reverse: bool) -> bool {
        self.0.traverse(reverse)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// A text label.
pub struct Text {
    pub name: &'static str,
    pub text: String,
    pub style: Style,
    pub alignment: ratatui::layout::Alignment,
    pub wrap: bool,
}

impl Text {
    pub fn new(name: &'static str, text: impl Into<String>) -> Self {
        Self {
            name,
            text: text.into(),
            style: Style::default(),
            alignment: ratatui::layout::Alignment::Left,
            wrap: true,
        }
    }

    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    pub fn alignment(mut self, alignment: ratatui::layout::Alignment) -> Self {
        self.alignment = alignment;
        self
    }

    pub fn set_text(&mut self, text: impl Into<String>) {
        self.text = text.into();
    }
}

impl Component for Text {
    fn name(&self) -> &'static str {
        self.name
    }

    fn render(&mut self, frame: &mut Frame, area: Rect, _theme: &Theme) {
        let paragraph = Paragraph::new(Line::from(Span::styled(&self.text, self.style)))
            .alignment(self.alignment);
        if self.wrap {
            frame.render_widget(paragraph.wrap(Wrap { trim: true }), area);
        } else {
            frame.render_widget(paragraph, area);
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// A button with a click handler.
pub struct Button {
    pub name: &'static str,
    pub label: String,
    pub on_click: Option<Box<dyn FnMut() + Send + Sync>>,
    pub style: Style,
    pub active: bool,
    pub hovered: bool,
    pub on_hover: Option<Box<dyn FnMut() + Send + Sync>>,
    pub on_focus: Option<Box<dyn FnMut() + Send + Sync>>,
    pub on_blur: Option<Box<dyn FnMut() + Send + Sync>>,
    pub on_right_click: Option<Box<dyn FnMut() + Send + Sync>>,
}

impl Button {
    pub fn new<F>(name: &'static str, label: impl Into<String>, on_click: F) -> Self
    where
        F: FnMut() + Send + Sync + 'static,
    {
        Self {
            name,
            label: label.into(),
            on_click: Some(Box::new(on_click)),
            style: Style::default(),
            active: false,
            hovered: false,
            on_hover: None,
            on_focus: None,
            on_blur: None,
            on_right_click: None,
        }
    }

    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    pub fn activate(&mut self) {
        if let Some(handler) = &mut self.on_click {
            handler();
        }
    }

    pub fn set_hovered(&mut self, hovered: bool) {
        self.hovered = hovered;
    }
}

impl Component for Button {
    fn name(&self) -> &'static str {
        self.name
    }

    fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let style = if self.active {
            Style::default()
                .bg(theme.selected)
                .fg(theme.background)
                .add_modifier(Modifier::BOLD)
        } else if self.hovered {
            self.style.bg(theme.card).add_modifier(Modifier::BOLD)
        } else {
            self.style
        };
        let button = Paragraph::new(Line::from(Span::styled(
            format!(" [ {} ] ", self.label),
            style,
        )))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme.card)),
        )
        .alignment(ratatui::layout::Alignment::Center);
        frame.render_widget(button, area);
    }

    fn handle_key(&mut self, key: KeyEvent) -> bool {
        match key {
            KeyEvent::Enter | KeyEvent::Char(' ') => {
                self.activate();
                true
            }
            _ => false,
        }
    }

    fn handle_mouse(&mut self, event: MouseEvent) -> bool {
        match event {
            MouseEvent::Move { .. } => {
                if !self.hovered {
                    if let Some(h) = &mut self.on_hover {
                        h();
                    }
                    self.hovered = true;
                }
                true
            }
            MouseEvent::RightClick { .. } => {
                if let Some(h) = &mut self.on_right_click {
                    h();
                    true
                } else {
                    false
                }
            }
            MouseEvent::LeftClick { .. } => {
                self.activate();
                true
            }
            _ => false,
        }
    }

    fn pointer_leave(&mut self) {
        self.hovered = false;
    }
    fn focus(&mut self) {
        self.active = true;
        if let Some(h) = &mut self.on_focus {
            h();
        }
    }
    fn blur(&mut self) {
        self.active = false;
        if let Some(h) = &mut self.on_blur {
            h();
        }
    }
    fn focusable(&self) -> bool {
        true
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// A single-line text input field.
pub struct Input {
    pub name: &'static str,
    pub value: String,
    pub placeholder: String,
    pub style: Style,
    pub focused: bool,
    pub on_change: Option<Box<dyn FnMut(String) + Send + Sync>>,
    pub on_enter: Option<Box<dyn FnMut(String) + Send + Sync>>,
    cursor: usize,
}

impl Input {
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            value: String::new(),
            placeholder: String::new(),
            style: Style::default(),
            focused: false,
            on_change: None,
            on_enter: None,
            cursor: 0,
        }
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn set_value(&mut self, value: impl Into<String>) {
        self.value = value.into();
        self.cursor = self.value.len();
    }
}

impl Component for Input {
    fn name(&self) -> &'static str {
        self.name
    }

    fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let display = if self.value.is_empty() {
            self.placeholder.clone()
        } else {
            self.value.clone()
        };
        let style = if self.focused {
            self.style
                .bg(theme.selected)
                .fg(theme.background)
                .add_modifier(Modifier::BOLD)
        } else {
            self.style
        };
        let input = Paragraph::new(Line::from(Span::styled(format!(" {display} "), style))).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(if self.focused {
                    theme.accent
                } else {
                    theme.card
                })),
        );
        frame.render_widget(input, area);
    }

    fn handle_key(&mut self, key: KeyEvent) -> bool {
        match key {
            KeyEvent::Char(c) => {
                self.value.insert(self.cursor, c);
                self.cursor += c.len_utf8();
                if let Some(h) = &mut self.on_change {
                    h(self.value.clone());
                }
                true
            }
            KeyEvent::Backspace => {
                if self.cursor > 0 {
                    self.cursor = self.value[..self.cursor]
                        .char_indices()
                        .next_back()
                        .map_or(0, |(i, _)| i);
                    self.value.remove(self.cursor);
                    if let Some(h) = &mut self.on_change {
                        h(self.value.clone());
                    }
                }
                true
            }
            KeyEvent::Enter => {
                if let Some(h) = &mut self.on_enter {
                    h(self.value.clone());
                }
                true
            }
            KeyEvent::Left => {
                self.cursor = self.value[..self.cursor]
                    .char_indices()
                    .next_back()
                    .map_or(0, |(i, _)| i);
                true
            }
            KeyEvent::Right => {
                self.cursor += self.value[self.cursor..]
                    .chars()
                    .next()
                    .map_or(0, char::len_utf8);
                true
            }
            _ => false,
        }
    }

    fn handle_mouse(&mut self, _event: MouseEvent) -> bool {
        false
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn blur(&mut self) {
        self.focused = false;
    }

    fn focusable(&self) -> bool {
        true
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// A list of selectable items.
pub struct List {
    pub name: &'static str,
    pub items: Vec<String>,
    pub selected: usize,
    pub style: Style,
    pub selected_style: Style,
    viewport: Rect,
    offset: usize,
}

impl List {
    pub fn new(name: &'static str, items: Vec<String>) -> Self {
        Self {
            name,
            items,
            selected: 0,
            style: Style::default(),
            viewport: Rect::default(),
            offset: 0,
            selected_style: Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        }
    }

    pub fn push(&mut self, item: impl Into<String>) {
        self.items.push(item.into());
        if self.selected >= self.items.len() && !self.items.is_empty() {
            self.selected = self.items.len() - 1;
        }
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.selected = 0;
    }

    pub fn selected_item(&self) -> Option<&str> {
        self.items.get(self.selected).map(|s| s.as_str())
    }

    pub fn selected_index(&self) -> usize {
        self.selected
    }
}

impl Component for List {
    fn name(&self) -> &'static str {
        self.name
    }

    fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme) {
        self.viewport = Block::bordered().inner(area);
        self.offset = self
            .offset
            .min(self.selected)
            .max((self.selected + 1).saturating_sub(self.viewport.height.max(1) as usize));
        let items: Vec<ListItem> = self
            .items
            .iter()
            .enumerate()
            .skip(self.offset)
            .take(self.viewport.height as usize)
            .map(|(i, item)| {
                let is_selected = i == self.selected;
                let style = if is_selected {
                    self.selected_style
                } else {
                    self.style
                };
                ListItem::new(Line::from(Span::styled(format!("  {item}"), style)))
            })
            .collect();

        let list = RtList::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(theme.muted)),
            )
            .style(Style::default().bg(theme.background).fg(theme.foreground));
        frame.render_widget(list, area);
    }

    fn handle_key(&mut self, key: KeyEvent) -> bool {
        match key {
            KeyEvent::Char('j') | KeyEvent::Down => {
                if !self.items.is_empty() {
                    self.selected = (self.selected + 1).min(self.items.len() - 1);
                }
                true
            }
            KeyEvent::Char('k') | KeyEvent::Up => {
                self.selected = self.selected.saturating_sub(1);
                true
            }
            KeyEvent::Enter | KeyEvent::Char(' ') => true,
            _ => false,
        }
    }

    fn handle_mouse(&mut self, event: MouseEvent) -> bool {
        match event {
            MouseEvent::LeftClick { x, y } if self.viewport.contains((x, y).into()) => {
                let index = self.offset + (y - self.viewport.y) as usize;
                if index < self.items.len() {
                    self.selected = index;
                }
                true
            }
            MouseEvent::ScrollDown { x: _, y: _ } => {
                if !self.items.is_empty() {
                    self.selected = (self.selected + 1).min(self.items.len() - 1);
                }
                true
            }
            MouseEvent::ScrollUp { x: _, y: _ } => {
                self.selected = self.selected.saturating_sub(1);
                true
            }
            _ => false,
        }
    }

    fn focusable(&self) -> bool {
        true
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// A scrollable container that renders a subset of its children based on a
/// scroll offset.
pub struct Scrollable {
    pub name: &'static str,
    pub children: Vec<Box<dyn Component>>,
    pub scroll: u16,
    pub item_height: u16,
}

impl Scrollable {
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            children: Vec::new(),
            scroll: 0,
            item_height: 1,
        }
    }

    pub fn add_child(&mut self, child: Box<dyn Component>) {
        self.children.push(child);
    }

    pub fn item_height(mut self, h: u16) -> Self {
        self.item_height = h;
        self
    }

    pub fn scroll_down(&mut self, max: u16) {
        let max_scroll = self
            .children
            .len()
            .saturating_sub(1)
            .saturating_mul(self.item_height as usize);
        if self.scroll < max_scroll as u16 {
            self.scroll = self.scroll.saturating_add(self.item_height);
        }
        let _ = max;
    }

    pub fn scroll_up(&mut self) {
        self.scroll = self.scroll.saturating_sub(self.item_height);
    }
}

impl Component for Scrollable {
    fn name(&self) -> &'static str {
        self.name
    }

    fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let height = self.item_height.max(1);
        let visible_rows = area.height.div_ceil(height);
        let start = ((self.scroll as usize) / height as usize).min(self.children.len());
        let end = (start + visible_rows as usize).min(self.children.len());
        for (i, child) in self
            .children
            .iter_mut()
            .enumerate()
            .skip(start)
            .take(end - start)
        {
            let row_y = area
                .y
                .saturating_add(((i - start) as u16).saturating_mul(height));
            if row_y >= area.y.saturating_add(area.height) {
                break;
            }
            child.render(
                frame,
                Rect {
                    x: area.x,
                    y: row_y,
                    width: area.width,
                    height: height.min(area.bottom() - row_y),
                },
                theme,
            );
        }
    }

    fn handle_mouse(&mut self, event: MouseEvent) -> bool {
        match event {
            MouseEvent::ScrollDown { x: _, y: _ } => {
                let max = self
                    .children
                    .len()
                    .saturating_mul(self.item_height as usize) as u16;
                self.scroll_down(max);
                true
            }
            MouseEvent::ScrollUp { x: _, y: _ } => {
                self.scroll_up();
                true
            }
            _ => false,
        }
    }

    fn focusable(&self) -> bool {
        false
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// A bordered panel container with an optional title.
pub struct Panel {
    pub name: &'static str,
    pub title: Option<String>,
    pub content: Box<dyn Component>,
    pub block: Block<'static>,
}

impl Panel {
    pub fn new(name: &'static str, content: Box<dyn Component>) -> Self {
        Self {
            name,
            title: None,
            content,
            block: Block::default().borders(Borders::ALL),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn border_style(mut self, style: Style) -> Self {
        self.block = self.block.border_style(style);
        self
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let mut block = self.block.clone();
        if let Some(ref title) = self.title {
            block = block.title(Line::from(Span::styled(
                format!(" {} ", title),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            )));
        }
        frame.render_widget(block, area);
        let inner = area.inner(ratatui::layout::Margin {
            vertical: 1,
            horizontal: 1,
        });
        self.content.render(frame, inner, theme);
    }

    fn handle_key(&mut self, key: KeyEvent) -> bool {
        self.content.handle_key(key)
    }

    fn handle_mouse(&mut self, event: MouseEvent) -> bool {
        self.content.handle_mouse(event)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

impl Component for Panel {
    fn name(&self) -> &'static str {
        self.name
    }

    fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme) {
        Panel::render(self, frame, area, theme);
    }

    fn handle_key(&mut self, key: KeyEvent) -> bool {
        Panel::handle_key(self, key)
    }

    fn handle_mouse(&mut self, event: MouseEvent) -> bool {
        Panel::handle_mouse(self, event)
    }

    fn focusable(&self) -> bool {
        self.content.focusable()
    }
    fn traverse(&mut self, reverse: bool) -> bool {
        self.content.traverse(reverse)
    }
    fn focus(&mut self) {
        self.content.focus();
    }
    fn blur(&mut self) {
        self.content.blur();
    }
    fn pointer_leave(&mut self) {
        self.content.pointer_leave();
    }
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// A registry of named components for dynamic screens.
pub struct ComponentRegistry {
    components: HashMap<String, Box<dyn Component>>,
}

impl ComponentRegistry {
    pub fn new() -> Self {
        Self {
            components: HashMap::new(),
        }
    }

    pub fn register(&mut self, name: impl Into<String>, component: Box<dyn Component>) {
        self.components.insert(name.into(), component);
    }

    pub fn get(&self, name: &str) -> Option<&dyn Component> {
        self.components.get(name).map(|c| c.as_ref())
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut dyn Component> {
        self.components.get_mut(name).map(|c| c.as_mut())
    }

    pub fn remove(&mut self, name: &str) -> Option<Box<dyn Component>> {
        self.components.remove(name)
    }

    pub fn names(&self) -> Vec<String> {
        self.components.keys().cloned().collect()
    }
}

impl Default for ComponentRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_activate_runs_handler() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Arc;
        let called = Arc::new(AtomicBool::new(false));
        let c = called.clone();
        let mut btn = Button::new("btn", "Click", move || {
            c.store(true, Ordering::SeqCst);
        });
        btn.activate();
        assert!(called.load(Ordering::SeqCst));
    }

    #[test]
    fn list_selection_moves() {
        let mut list = List::new("list", vec!["a".into(), "b".into(), "c".into()]);
        assert_eq!(list.selected_item(), Some("a"));
        list.handle_key(KeyEvent::Char('j'));
        assert_eq!(list.selected_item(), Some("b"));
    }

    #[test]
    fn container_focus_cycles() {
        let mut container = Container::vertical("test");
        container.add_child(Box::new(List::new("a", vec!["1".into()])));
        container.add_child(Box::new(List::new("b", vec!["2".into()])));
        container.focus_next();
        assert_eq!(container.focus_index, Some(1));
        container.focus_next();
        assert_eq!(container.focus_index, Some(0));
    }
}
