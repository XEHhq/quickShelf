//! Quick Shelf - Core TUI Framework
//!
//! This library provides the core terminal UI framework for building
//! mouse/keyboard-controllable terminal interfaces with plugin support.

pub mod config;
pub mod images;
pub mod ipc;
pub mod shortcuts;
pub mod themes;
pub mod tui;

#[cfg(feature = "gtk-ui")]
pub mod ui;

/// Plugin trait for extending Quick Shelf with custom screens
pub trait ShelfPlugin: Send + Sync {
    /// Unique name of this plugin
    fn name(&self) -> &'static str;

    /// Run the plugin's TUI. Returns Ok(()) on normal exit.
    fn run(&mut self, terminal: &mut ratatui::Terminal<ratatui::backend::CrosstermBackend<std::io::Stdout>>) -> std::io::Result<()>;

    /// Optional: help text for this plugin
    fn help(&self) -> Option<&'static str> {
        None
    }
}

/// Built-in shelf TUI (app launcher + image shelf)
pub use tui::run_tui;

/// Config mode for Quick Shelf itself
pub mod config_mode {
    use crate::config::ShelfConfig;
    use crate::images::ImageManager;
    use crate::shortcuts::ShortcutManager;
    use crate::themes::list_available_themes;
    use crossterm::{
        event::{self, Event, KeyCode, KeyEventKind},
        terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
        execute,
    };
    use ratatui::{
        backend::CrosstermBackend,
        layout::{Alignment, Constraint, Direction, Layout},
        style::{Color, Modifier, Style},
        text::{Line, Span},
        widgets::{Block, Borders, Clear, List, ListItem, Paragraph},
        Frame, Terminal,
    };
    use std::io::{self, Stdout};

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum ConfigSection {
        General,
        Appearance,
        Layout,
        Themes,
        About,
    }

    pub struct ConfigApp {
        pub config: ShelfConfig,
        pub selected_section: ConfigSection,
        pub selected_item: usize,
        pub sections: Vec<ConfigSection>,
        pub message: String,
    }

    impl ConfigApp {
        pub fn new() -> Self {
            let config = ShelfConfig::load();
            Self {
                config,
                selected_section: ConfigSection::General,
                selected_item: 0,
                sections: vec![
                    ConfigSection::General,
                    ConfigSection::Appearance,
                    ConfigSection::Layout,
                    ConfigSection::Themes,
                    ConfigSection::About,
                ],
                message: "Quick Shelf Configuration".into(),
            }
        }

        pub fn section_items(&self, section: ConfigSection) -> Vec<(String, String, &'static str)> {
            match section {
                ConfigSection::General => vec![
                    ("Theme".to_string(), self.config.theme.clone(), "Theme name (bitzdots, tokyonight, catppuccin, nord, dracula, gruvbox, everforest, rose-pine)"),
                    ("Homescreen Anchor".to_string(), self.config.homescreen_anchor.clone(), "top-right, top-left, bottom-right, bottom-left"),
                ],
                ConfigSection::Appearance => vec![
                    ("Margin Top".to_string(), self.config.margin_top.to_string(), "px"),
                    ("Margin Right".to_string(), self.config.margin_right.to_string(), "px"),
                    ("Margin Bottom".to_string(), self.config.margin_bottom.to_string(), "px"),
                    ("Margin Left".to_string(), self.config.margin_left.to_string(), "px"),
                    ("Width".to_string(), self.config.width.to_string(), "px"),
                    ("Max Height".to_string(), self.config.max_height.to_string(), "px"),
                ],
                ConfigSection::Layout => vec![
                    ("Default View".to_string(), self.config.default_view.clone(), "both, apps, media"),
                    ("Layer".to_string(), self.config.layer.clone(), "bottom, top, overlay"),
                    ("TUI Width %".to_string(), self.config.tui.layout.width_percent.to_string(), "1-100"),
                    ("TUI Height %".to_string(), self.config.tui.layout.height_percent.to_string(), "1-100"),
                    ("Show Details".to_string(), self.config.tui.layout.show_details.to_string(), "true/false"),
                ],
                ConfigSection::Themes => {
                    let current = &self.config.theme;
                    let mut items = vec![("Active Theme".to_string(), current.clone(), "Press Enter to cycle")];
                    let themes: Vec<_> = list_available_themes().into_iter().collect();
                    for t in &themes {
                        let status = if t == current { "✓ Active" } else { "Available" };
                        items.push((t.to_string(), status.into(), ""));
                    }
                    items
                }
                ConfigSection::About => vec![
                    ("Version".to_string(), env!("CARGO_PKG_VERSION").into(), ""),
                    ("Repository".to_string(), "https://github.com/XEHhq/quickshelf".into(), ""),
                    ("License".to_string(), "Quick Shelf Source and Non-Commercial Agreement".into(), ""),
                ],
            }
        }

        pub fn current_items(&self) -> Vec<(String, String, &'static str)> {
            self.section_items(self.selected_section)
        }
    }

    pub fn run_config_mode() -> io::Result<()> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;

        let result = run_config_app(&mut terminal);

        disable_raw_mode()?;
        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
        terminal.show_cursor()?;

        result
    }

    fn run_config_app(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> io::Result<()> {
        let mut app = ConfigApp::new();

        loop {
            terminal.draw(|f| draw_config(f, &app))?;

            if event::poll(std::time::Duration::from_millis(100))? {
                match event::read()? {
                    Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => break,
                        KeyCode::Char('j') | KeyCode::Down => app.selected_item = (app.selected_item + 1) % app.current_items().len().max(1),
                        KeyCode::Char('k') | KeyCode::Up => {
                            let len = app.current_items().len().max(1);
                            app.selected_item = (app.selected_item + len - 1) % len;
                        }
                        KeyCode::Char('h') | KeyCode::Left => {
                            let idx = app.sections.iter().position(|s| *s == app.selected_section).unwrap_or(0);
                            app.selected_section = app.sections[(idx + app.sections.len() - 1) % app.sections.len()];
                            app.selected_item = 0;
                        }
                        KeyCode::Char('l') | KeyCode::Right => {
                            let idx = app.sections.iter().position(|s| *s == app.selected_section).unwrap_or(0);
                            app.selected_section = app.sections[(idx + 1) % app.sections.len()];
                            app.selected_item = 0;
                        }
                        KeyCode::Enter | KeyCode::Char(' ') => {
                            // Cycle value for current item
                            let items = app.current_items();
                            if let Some((label, _, _)) = items.get(app.selected_item) {
                                cycle_value(&mut app.config, label);
                                app.message = format!("{} updated", label);
                            }
                        }
                        KeyCode::Char('s') => {
                            if let Err(e) = app.config.save() {
                                app.message = format!("Save failed: {}", e);
                            } else {
                                app.message = "Configuration saved".into();
                            }
                        }
                        KeyCode::Char('r') => {
                            app.config = ShelfConfig::load();
                            app.message = "Reloaded from disk".into();
                        }
                        _ => {}
                    },
                    _ => {}
                }
            }
        }

        app.config.save().ok();
        Ok(())
    }

    fn cycle_value(config: &mut ShelfConfig, label: &str) {
        match label {
            "Theme" => {
                let themes: Vec<_> = list_available_themes().into_iter().collect();
                let idx = themes.iter().position(|t| *t == config.theme).unwrap_or(0);
                config.theme = themes[(idx + 1) % themes.len()].to_string();
            }
            "Homescreen Anchor" => {
                let opts = ["top-right", "top-left", "bottom-right", "bottom-left"];
                let idx = opts.iter().position(|o| *o == config.homescreen_anchor).unwrap_or(0);
                config.homescreen_anchor = opts[(idx + 1) % opts.len()].into();
            }
            "Default View" => {
                let opts = ["both", "apps", "media"];
                let idx = opts.iter().position(|o| *o == config.default_view).unwrap_or(0);
                config.default_view = opts[(idx + 1) % opts.len()].into();
            }
            "Layer" => {
                let opts = ["bottom", "top", "overlay"];
                let idx = opts.iter().position(|o| *o == config.layer).unwrap_or(0);
                config.layer = opts[(idx + 1) % opts.len()].into();
            }
            "Show Details" => {
                config.tui.layout.show_details = !config.tui.layout.show_details;
            }
            "TUI Width %" => {
                config.tui.layout.width_percent = (config.tui.layout.width_percent + 10).min(100);
                if config.tui.layout.width_percent > 90 { config.tui.layout.width_percent = 50; }
            }
            "TUI Height %" => {
                config.tui.layout.height_percent = (config.tui.layout.height_percent + 10).min(100);
                if config.tui.layout.height_percent > 90 { config.tui.layout.height_percent = 50; }
            }
            _ if label.contains("Margin") || label == "Width" || label == "Max Height" => {
                // Cycle through common values
                let current = match label {
                    "Margin Top" => config.margin_top,
                    "Margin Right" => config.margin_right,
                    "Margin Bottom" => config.margin_bottom,
                    "Margin Left" => config.margin_left,
                    "Width" => config.width,
                    "Max Height" => config.max_height,
                    _ => return,
                };
                let next = match current {
                    0..=24 => 24,
                    25..=40 => 40,
                    41..=60 => 60,
                    _ => 0,
                };
                match label {
                    "Margin Top" => config.margin_top = next,
                    "Margin Right" => config.margin_right = next,
                    "Margin Bottom" => config.margin_bottom = next,
                    "Margin Left" => config.margin_left = next,
                    "Width" => config.width = next,
                    "Max Height" => config.max_height = next,
                    _ => {}
                };
            }
            _ => {}
        }
    }

    fn draw_config(f: &mut Frame, app: &ConfigApp) {
        let theme = &app.config.tui;
        let bg = parse_color(&theme.background);
        let fg = parse_color(&theme.foreground);
        let accent = parse_color(&theme.accent);
        let muted = parse_color(&theme.muted);
        let selected = parse_color(&theme.selected);

        let header_style = Style::default().bg(bg).fg(accent).add_modifier(Modifier::BOLD);
        let row_style = Style::default().bg(bg).fg(fg);
        let selected_style = Style::default().bg(accent).fg(bg).add_modifier(Modifier::BOLD);
        let hint_style = Style::default().bg(bg).fg(muted);
        let section_style = Style::default().bg(bg).fg(accent).add_modifier(Modifier::BOLD);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // title
                Constraint::Length(2), // section tabs
                Constraint::Min(0),    // list
                Constraint::Length(3), // footer
            ])
            .split(f.area());

        // Title
        let title = Paragraph::new(Span::styled(" Quick Shelf Config ", header_style))
            .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(accent)))
            .alignment(Alignment::Center);
        f.render_widget(title, chunks[0]);

        // Section tabs
        let tab_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(app.sections.iter().map(|_| Constraint::Ratio(1, app.sections.len() as u32)).collect::<Vec<_>>())
            .split(chunks[1]);

        for (i, section) in app.sections.iter().enumerate() {
            let is_active = app.selected_section == *section;
            let style = if is_active { selected_style } else { section_style };
            let label = match section {
                ConfigSection::General => " General ",
                ConfigSection::Appearance => " Appearance ",
                ConfigSection::Layout => " Layout ",
                ConfigSection::Themes => " Themes ",
                ConfigSection::About => " About ",
            };
            let tab = Paragraph::new(Span::styled(label, style)).alignment(Alignment::Center);
            f.render_widget(tab, tab_chunks[i]);
        }

        // Settings list
        let items: Vec<ListItem> = app
            .current_items()
            .iter()
            .enumerate()
            .map(|(i, (label, value, hint))| {
                let is_selected = app.selected_item == i;
                let style = if is_selected { selected_style } else { row_style };
                let lines = vec![
                    Line::from(Span::styled(format!("  {}", label), style.add_modifier(Modifier::BOLD))),
                    Line::from(Span::styled(format!("     {}  ({})", value, hint), hint_style)),
                ];
                ListItem::new(lines).style(style)
            })
            .collect();

        let list = List::new(items)
            .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(accent)))
            .style(row_style);
        f.render_widget(list, chunks[2]);

        // Footer
        let footer_text = " j/k: navigate item  •  h/l: switch section  •  enter/space: cycle value  •  s: save  •  r: reload  •  q: quit";
        let footer = Paragraph::new(Span::styled(footer_text, hint_style)).alignment(Alignment::Center);
        f.render_widget(footer, chunks[3]);

        // Message overlay
        if !app.message.is_empty() {
            let area = centered_rect(60, 10, f.area());
            f.render_widget(Clear, area);
            let msg = Paragraph::new(Span::styled(
                format!("  {}  ", app.message),
                Style::default().bg(selected).fg(bg).add_modifier(Modifier::BOLD),
            ))
            .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(accent)))
            .alignment(Alignment::Center);
            f.render_widget(msg, area);
        }
    }

    fn centered_rect(percent_x: u16, percent_y: u16, r: ratatui::layout::Rect) -> ratatui::layout::Rect {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage((100 - percent_y) / 2),
                Constraint::Percentage(percent_y),
                Constraint::Percentage((100 - percent_y) / 2),
            ])
            .split(r);
        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ])
            .split(vertical[1])[1]
    }

    fn parse_color(hex: &str) -> Color {
        let hex = hex.trim_start_matches('#');
        let hex = hex.get(..6).unwrap_or(hex);
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
        Color::Rgb(r, g, b)
    }
}