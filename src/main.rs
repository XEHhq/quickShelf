//! QuickShelf - TUI application container entry point.
//!
//! Launches the QuickShelf container with applications registered on top of
//! the framework. Applications implement [`quick_shelf::app::Application`]
//! and are managed by the [`quick_shelf::runtime::Runtime`] container.

use quick_shelf::{
    app::{Application, AppLifecycle},
    event::{KeyEvent, MouseEvent},
    runtime::Runtime,
    theme::Theme,
};
use ratatui::{
    layout::{Alignment, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, ListItem, Paragraph},
    Frame,
};
use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

// ---------------------------------------------------------------------------
// DevDots Configuration Screen application
// ---------------------------------------------------------------------------

/// A configuration screen demonstrating nested components, theming, and
/// state management built on the QuickShelf component system.
struct ConfigScreenApp {
    theme: Theme,
    selected_section: usize,
    selected_item: usize,
    sections: Vec<&'static str>,
    message: String,
    dirty: bool,
}

impl ConfigScreenApp {
    fn new() -> Self {
        let theme = Theme::named("bitzdots");
        let sections = vec![
            "General ", "Appearance ", "Layout ", "Themes ", "Plugins ", " About ",
        ];
        Self {
            theme,
            selected_section: 0,
            selected_item: 0,
            sections,
            message: "QuickShelf Configuration".into(),
            dirty: false,
        }
    }

    fn current_items(&self) -> Vec<(&str, &str, &str)> {
        match self.selected_section {
            0 => vec![
                ("Theme", "bitzdots", "Theme name"),
                ("Version", env!("CARGO_PKG_VERSION"), "QuickShelf Core version"),
            ],
            1 => vec![
                ("Accent", "#d46478", "Accent color (hex)"),
                ("Background", "#160d11", "Background color (hex)"),
                ("Foreground", "#f8e4df", "Foreground color (hex)"),
            ],
            2 => vec![
                ("Width %", "92", "Terminal width percentage"),
                ("Height %", "92", "Terminal height percentage"),
                ("Aspect Ratio", "1:1", "Aspect ratio constraint"),
            ],
            3 => vec![
                ("Active Theme", "bitzdots", "Press Enter to cycle"),
                ("tokyonight", "", "Available theme"),
                ("catppuccin", "", "Available theme"),
                ("nord", "", "Available theme"),
            ],
            4 => vec![
                ("config-screen", "enabled", "Press Enter to toggle"),
                ("image-shelf", "enabled", "Press Enter to toggle"),
            ],
            5 => vec![
                ("Version", env!("CARGO_PKG_VERSION"), "QuickShelf Core version"),
                ("Repository", "github.com/bitzzdev/quickShelf", "Source code"),
                ("License", "QuickShelf Custom License", "License info"),
            ],
            _ => vec![],
        }
    }

    fn apply_value(&mut self, label: &str, value: &str) {
        match label {
            "Theme" => {
                self.theme = Theme::named(value);
                self.message = format!("Theme set to {}", value);
            }
            "Width %" | "Height %" => {
                self.message = format!("{} set to {}%", label, value);
            }
            "Aspect Ratio" => {
                self.message = format!("Aspect ratio set to {}", value);
            }
            "Accent" | "Background" | "Foreground" => {
                self.message = format!("{} color updated", label);
            }
            _ => {}
        }
        self.dirty = true;
    }
}

impl AppLifecycle for ConfigScreenApp {}

impl Application for ConfigScreenApp {
    fn name(&self) -> &'static str {
        "config-screen"
    }

    fn description(&self) -> &'static str {
        "DevDots configuration screen built on QuickShelf"
    }

    fn theme(&self) -> &Theme {
        &self.theme
    }

    fn handle_key(&mut self, key: KeyEvent) -> bool {
        let items = self.current_items();
        let len = items.len();

        match key {
            KeyEvent::Char('q') | KeyEvent::Esc => return true,
            KeyEvent::Char('j') | KeyEvent::Down => {
                self.selected_item = (self.selected_item + 1).min(len.saturating_sub(1));
                false
            }
            KeyEvent::Char('k') | KeyEvent::Up => {
                self.selected_item = self.selected_item.saturating_sub(1);
                false
            }
            KeyEvent::Char('h') | KeyEvent::Left => {
                self.selected_section = (self.selected_section + self.sections.len() - 1)
                    % self.sections.len();
                self.selected_item = 0;
                false
            }
            KeyEvent::Char('l') | KeyEvent::Right => {
                self.selected_section = (self.selected_section + 1) % self.sections.len();
                self.selected_item = 0;
                false
            }
            KeyEvent::Enter | KeyEvent::Char(' ') => {
                let items = self.current_items();
                if let Some((label, value, _)) = items.get(self.selected_item) {
                    let label = label.to_string();
                    let value = value.to_string();
                    self.apply_value(&label, &value);
                }
                false
            }
            KeyEvent::Char('s') => {
                self.dirty = false;
                self.message = "Configuration saved".into();
                false
            }
            KeyEvent::Char('r') => {
                self.message = "Configuration reloaded".into();
                false
            }
            _ => false,
        }
    }

    fn handle_mouse(&mut self, event: MouseEvent) {
        match event {
            MouseEvent::ScrollDown { x: _, y: _ } => {
                let len = self.current_items().len();
                self.selected_item = (self.selected_item + 1).min(len.saturating_sub(1));
            }
            MouseEvent::ScrollUp { x: _, y: _ } => {
                self.selected_item = self.selected_item.saturating_sub(1);
            }
            _ => {}
        }
    }

    fn render(&mut self, frame: &mut Frame, area: Rect) {
        let theme = &self.theme;

        let outer = Block::default()
            .title(Line::from(Span::styled(
                " 󰒓  DevDots Configuration ",
                Style::default().fg(theme.accent).add_modifier(Modifier::BOLD),
            )))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.accent))
            .style(Style::default().bg(theme.background).fg(theme.foreground));
        frame.render_widget(outer, area);
        let inner = area.inner(ratatui::layout::Margin {
            vertical: 1,
            horizontal: 1,
        });

        // Section tabs.
        let tab_h = 2u16;
        let tab_area = Rect {
            x: inner.x,
            y: inner.y,
            width: inner.width,
            height: tab_h.min(inner.height),
        };
        let tab_width = tab_area.width / self.sections.len() as u16;
        for (i, section) in self.sections.iter().enumerate() {
            let is_active = i == self.selected_section;
            let style = if is_active {
                Style::default()
                    .bg(theme.accent)
                    .fg(theme.background)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.accent)
            };
            let tab = Paragraph::new(Span::styled(*section, style))
                .alignment(Alignment::Center);
            let tab_rect = Rect {
                x: tab_area.x + i as u16 * tab_width,
                y: tab_area.y,
                width: if i == self.sections.len() - 1 {
                    tab_area.width.saturating_sub(i as u16 * tab_width)
                } else {
                    tab_width
                },
                height: tab_area.height,
            };
            frame.render_widget(tab, tab_rect);
        }

        // Settings list.
        let list_area = Rect {
            x: inner.x,
            y: inner.y.saturating_add(tab_h),
            width: inner.width,
            height: inner.height.saturating_sub(tab_h),
        };
        let items = self.current_items();
        let rows: Vec<ListItem> = items
            .iter()
            .enumerate()
            .map(|(i, (label, value, hint))| {
                let is_selected = i == self.selected_item;
                let style = if is_selected {
                    Style::default()
                        .fg(theme.foreground)
                        .bg(theme.selected)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(theme.foreground)
                };
                let line = Line::from(vec![
                    Span::styled(format!("  {label}  "), style),
                    Span::styled(
                        format!("{:<20}  ({})", value, hint),
                        Style::default().fg(theme.muted),
                    ),
                ]);
                ListItem::new(line).style(style)
            })
            .collect();
        let ratatui_list = ratatui::widgets::List::new(rows)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(theme.card)),
            )
            .style(Style::default().bg(theme.background).fg(theme.foreground));
        frame.render_widget(ratatui_list, list_area);

        // Footer hint.
        let footer_y = inner.y.saturating_add(inner.height).saturating_sub(1);
        if footer_y > inner.y {
            let hint = Paragraph::new(Span::styled(
                " j/k: navigate  •  h/l: section  •  enter: cycle  •  s: save  •  r: reload  •  q: quit ",
                Style::default().fg(theme.muted),
            ));
            frame.render_widget(hint, Rect {
                x: inner.x,
                y: footer_y,
                width: inner.width,
                height: 1,
            });
        }

        // Message overlay.
        if !self.message.is_empty() {
            let msg_area = quick_shelf::renderer::centered_rect(60, 12, area);
            frame.render_widget(Clear, msg_area);
            let msg = Paragraph::new(Span::styled(
                format!("  {}  ", self.message),
                Style::default().bg(theme.selected).fg(theme.background).add_modifier(Modifier::BOLD),
            ))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(theme.accent)),
            )
            .alignment(Alignment::Center);
            frame.render_widget(msg, msg_area);
        }
    }

    fn help(&self) -> Option<&'static str> {
        Some("Config Screen: q quit | j/k navigate | h/l section | enter cycle | s save | r reload")
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

// ---------------------------------------------------------------------------
// DevDots Image Shelf application
// ---------------------------------------------------------------------------

/// An image shelf demonstrating bento/list views, thumbnails, selection, and
/// drag-reorder built on the QuickShelf component system.
struct ImageShelfApp {
    theme: Theme,
    images: Vec<ImageEntry>,
    selected: usize,
    view_mode: ViewMode,
    message: String,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum ViewMode {
    Bento,
    List,
}

#[allow(dead_code)]
struct ImageEntry {
    id: String,
    name: String,
    path: String,
    width: u32,
    height: u32,
}

impl ImageShelfApp {
    fn new() -> Self {
        Self {
            theme: Theme::named("bitzdots"),
            images: Vec::new(),
            selected: 0,
            view_mode: ViewMode::Bento,
            message: "Image shelf is empty. Drop images here.".into(),
        }
    }

    fn render_bento(&self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let cols = if area.width >= 82 { 3 } else { 2 };
        let card_w = area.width / cols as u16;
        let card_h = 7u16;
        let max_visible = (cols as u16 * (area.height / card_h)) as usize;
        let scroll_offset = if self.selected >= max_visible {
            (self.selected / cols) * cols
        } else {
            0
        };

        for (slot, item) in self.images.iter().enumerate().skip(scroll_offset).take(max_visible) {
            let visible_idx = slot - scroll_offset;
            let col = (visible_idx % cols) as u16;
            let row = (visible_idx / cols) as u16;
            let card_rect = Rect {
                x: area.x + col * card_w,
                y: area.y + row * card_h,
                width: card_w.saturating_sub(1),
                height: card_h,
            };
            let is_sel = slot == self.selected;
            let border_color = if is_sel { theme.accent } else { theme.card };
            let bg_color = if is_sel { theme.selected } else { theme.card };

            let block = Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(border_color))
                .style(Style::default().bg(bg_color));
            frame.render_widget(block, card_rect);

            let inner_x = card_rect.x.saturating_add(1);
            let inner_y = card_rect.y.saturating_add(1);
            let inner_w = card_rect.width.saturating_sub(2);

            let badge = Line::from(Span::styled(
                " 󰋩 ",
                Style::default().fg(theme.accent).add_modifier(Modifier::BOLD),
            ));
            frame.render_widget(
                Paragraph::new(badge),
                Rect { x: inner_x, y: inner_y, width: inner_w, height: 1 },
            );

            let text_y = inner_y + 2;
            if text_y < card_rect.y + card_rect.height.saturating_sub(1) {
                let title_style = if is_sel {
                    Style::default().fg(theme.foreground).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(theme.foreground)
                };
                let title = Line::from(Span::styled(
                    format!("{:<width$}", item.name, width = inner_w as usize),
                    title_style,
                ));
                frame.render_widget(
                    Paragraph::new(title),
                    Rect { x: inner_x, y: text_y, width: inner_w, height: 1 },
                );
            }

            let detail_y = inner_y + 3;
            if detail_y < card_rect.y + card_rect.height.saturating_sub(1) {
                let detail = Line::from(Span::styled(
                    format!(
                        "{:<width$}",
                        format!("{}x{} px", item.width, item.height),
                        width = inner_w as usize
                    ),
                    Style::default().fg(theme.muted),
                ));
                frame.render_widget(
                    Paragraph::new(detail),
                    Rect { x: inner_x, y: detail_y, width: inner_w, height: 1 },
                );
            }
        }
    }

    fn render_list(&self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let items: Vec<ListItem> = self
            .images
            .iter()
            .enumerate()
            .map(|(i, item)| {
                let is_selected = i == self.selected;
                let style = if is_selected {
                    Style::default().fg(theme.foreground).bg(theme.selected).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(theme.foreground)
                };
                let line = Line::from(vec![
                    Span::styled(" 󰋩 ", Style::default().fg(theme.accent)),
                    Span::styled(format!("{:<26}", item.name), style),
                    Span::styled(
                        format!(" {}x{} px", item.width, item.height),
                        Style::default().fg(theme.muted),
                    ),
                ]);
                ListItem::new(line)
            })
            .collect();
        let ratatui_list = ratatui::widgets::List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(theme.accent)),
            )
            .style(Style::default().bg(theme.background).fg(theme.foreground));
        frame.render_widget(ratatui_list, area);
    }
}

impl AppLifecycle for ImageShelfApp {}

impl Application for ImageShelfApp {
    fn name(&self) -> &'static str {
        "image-shelf"
    }

    fn description(&self) -> &'static str {
        "DevDots image shelf built on QuickShelf"
    }

    fn theme(&self) -> &Theme {
        &self.theme
    }

    fn handle_key(&mut self, key: KeyEvent) -> bool {
        let len = self.images.len();
        match key {
            KeyEvent::Char('q') | KeyEvent::Esc => return true,
            KeyEvent::Char('v') | KeyEvent::Char('m') => {
                self.view_mode = match self.view_mode {
                    ViewMode::Bento => ViewMode::List,
                    ViewMode::List => ViewMode::Bento,
                };
                self.message = format!("View mode: {:?}", self.view_mode);
                false
            }
            KeyEvent::Char('d') | KeyEvent::Delete => {
                if !self.images.is_empty() {
                    self.images.remove(self.selected);
                    if self.selected > 0 {
                        self.selected -= 1;
                    }
                    self.message = "Image removed".into();
                }
                false
            }
            KeyEvent::Char('r') => {
                self.message = "Refreshed".into();
                false
            }
            KeyEvent::Up | KeyEvent::Char('k') => {
                self.selected = self.selected.saturating_sub(1);
                false
            }
            KeyEvent::Down | KeyEvent::Char('j') => {
                self.selected = (self.selected + 1).min(len.saturating_sub(1));
                false
            }
            KeyEvent::Enter | KeyEvent::Char(' ') => {
                if let Some(img) = self.images.get(self.selected) {
                    self.message = format!("Opened {}", img.name);
                }
                false
            }
            _ => false,
        }
    }

    fn handle_mouse(&mut self, event: MouseEvent) {
        let len = self.images.len();
        match event {
            MouseEvent::LeftClick { y, .. } if len > 0 => {
                let row = y.saturating_sub(1) as usize;
                self.selected = row.min(len - 1);
            }
            MouseEvent::ScrollDown { x: _, y: _ } => {
                self.selected = (self.selected + 1).min(len.saturating_sub(1));
            }
            MouseEvent::ScrollUp { x: _, y: _ } => {
                self.selected = self.selected.saturating_sub(1);
            }
            _ => {}
        }
    }

    fn handle_paste(&mut self, text: &str) {
        for raw in text.split_whitespace() {
            let path = raw.trim().trim_start_matches("file://");
            let path = std::path::Path::new(path);
            if quick_shelf::images::ImageManager::is_image_path(path) {
                let id = format!(
                    "img_{}",
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap()
                        .as_secs()
                );
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("image")
                    .to_string();
                let display = name.clone();
                self.images.push(ImageEntry {
                    id,
                    name,
                    path: path.to_string_lossy().to_string(),
                    width: 0,
                    height: 0,
                });
                self.message = format!("Added: {}", display);
            }
        }
    }

    fn render(&mut self, frame: &mut Frame, area: Rect) {
        let theme = &self.theme;

        let view_badge = match self.view_mode {
            ViewMode::Bento => " [Bento] ",
            ViewMode::List => " [List] ",
        };

        let outer = Block::default()
            .title(Line::from(vec![
                Span::styled(" 󰋩  Image Shelf ", Style::default().fg(theme.accent).add_modifier(Modifier::BOLD)),
                Span::styled(view_badge, Style::default().fg(theme.accent)),
            ]))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.accent))
            .style(Style::default().bg(theme.background).fg(theme.foreground));
        frame.render_widget(outer, area);
        let inner = area.inner(ratatui::layout::Margin { vertical: 1, horizontal: 1 });

        if self.images.is_empty() {
            let empty = Paragraph::new(Span::styled(
                "Image shelf is empty. Drop images here.",
                Style::default().fg(theme.muted),
            ))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(theme.card)),
            )
            .alignment(Alignment::Center);
            frame.render_widget(empty, inner);
        } else {
            match self.view_mode {
                ViewMode::Bento => self.render_bento(frame, inner, theme),
                ViewMode::List => self.render_list(frame, inner, theme),
            }
        }

        let footer_y = inner.y.saturating_add(inner.height).saturating_sub(1);
        if footer_y > inner.y {
            let footer = Paragraph::new(Span::styled(
                format!(" {} ", self.message),
                Style::default().fg(theme.muted),
            ));
            frame.render_widget(footer, Rect { x: inner.x, y: footer_y, width: inner.width, height: 1 });
        }
    }

    fn help(&self) -> Option<&'static str> {
        Some("Image Shelf: q quit | v/m toggle view | d delete | r refresh | enter open | drop images")
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

// ---------------------------------------------------------------------------
// Container entry point
// ---------------------------------------------------------------------------

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let action = args.get(1).map(|s| s.as_str()).unwrap_or("run");

    match action {
        "--help" | "-h" => {
            print_help();
            return Ok(());
        }
        "--version" | "-v" => {
            println!("quick-shelf {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        "run" | "" => {}
        other => {
            eprintln!("Unknown option: {other}");
            print_help();
            std::process::exit(1);
        }
    }

    let theme = Theme::named("bitzdots");
    let mut runtime = Runtime::new(theme)?;
    runtime.register(Box::new(ConfigScreenApp::new()));
    runtime.register(Box::new(ImageShelfApp::new()));
    runtime.set_active(0);
    runtime.run()
}

fn print_help() {
    println!(
        r#"quick-shelf v{}
QuickShelf - extensible TUI application container

USAGE:
    quick-shelf [OPTIONS]

OPTIONS:
    run          Launch the container with registered applications
    --help, -h   Print this help message
    --version, -v Print version information

APPLICATIONS:
    config-screen  DevDots configuration screen
    image-shelf    DevDots image shelf

QuickShelf is a reusable TUI framework. Developers register applications
that implement the `Application` trait and run them inside the container.
"#,
        env!("CARGO_PKG_VERSION")
    );
}
