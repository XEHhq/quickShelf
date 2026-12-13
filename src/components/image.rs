//! Image component: renders an inline terminal image with graceful fallback.

use crate::component::{Component, ComponentId, EventOutcome};
use crate::event::Event;
use crate::image::{ImageCapability, ImageItem, ImageManager};
use crate::layout::{Alignment, BoxModel, Rect};
use crate::state::AppState;
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

pub struct Image {
    pub id: ComponentId,
    pub item: ImageItem,
    pub box_model: BoxModel,
    pub focused: bool,
}

impl Image {
    pub fn new(path: impl Into<std::path::PathBuf>) -> Self {
        Self {
            id: ComponentId::new("image"),
            item: ImageItem::new(path),
            box_model: BoxModel::none(),
            focused: false,
        }
    }
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = ComponentId::new(id);
        self
    }
    pub fn scale(mut self, scale: crate::image::ScaleMode) -> Self {
        self.item.scale = scale;
        self
    }
    pub fn max_size(mut self, w: u16, h: u16) -> Self {
        self.item.max_width = w;
        self.item.max_height = h;
        self
    }
}

impl Component for Image {
    fn id(&self) -> ComponentId {
        self.id.clone()
    }
    fn box_model(&self) -> BoxModel {
        self.box_model
    }
    fn wants_focus(&self) -> bool {
        false
    }
    fn render(&self, frame: &mut Frame<'_>, area: Rect, state: &AppState) {
        let inner = self.box_model.inner(area);
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Rgb(48, 54, 61)));
        frame.render_widget(block, inner);
        let content = self.box_model.frame(inner);
        // Render image via a one-shot manager; in production the manager is held
        // by the App and shared. Here we create a transient manager to keep the
        // component self-contained for config-driven usage.
        let mut mgr = ImageManager::new();
        let cap = ImageManager::detect();
        if let Ok(rendered) = mgr.render(&self.item, content) {
            // For Kitty / iTerm2 capable terminals, emit the escape sequence
            // directly to stdout so the terminal renders the inline image.
            // Ratatui's buffer cannot interpret raw OSC/Kitty sequences.
            if cap != ImageCapability::None {
                use std::io::Write;
                let _ = std::io::stdout().write_all(rendered.sequence.as_bytes());
                let _ = std::io::stdout().flush();
            } else {
                // No inline image support: show a text placeholder.
                let text = if rendered.sequence.contains("[ image:") {
                    rendered.sequence.clone()
                } else {
                    format!(
                        "image: {} [{}x{}]",
                        self.item.id, content.width, content.height
                    )
                };
                let para = Paragraph::new(text)
                    .alignment(Alignment::Left)
                    .style(Style::default().fg(Color::Rgb(139, 148, 158)));
                frame.render_widget(para, content);
            }
        }
        let _ = state;
    }
    fn handle_event(&mut self, _event: &Event, _state: &mut AppState) -> EventOutcome {
        EventOutcome::Ignored
    }
}

impl Default for Image {
    fn default() -> Self {
        Self::new(std::path::PathBuf::from(""))
    }
}
