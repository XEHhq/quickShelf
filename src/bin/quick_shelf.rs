//! QuickShelf framework launcher.

use quickshelf::{
    event::KeyEventCode, state::AppState, App, AppConfig, Component, ComponentId, Event,
    EventOutcome, VERSION,
};
use ratatui::{layout::Rect, widgets::Paragraph, Frame};

struct ShellScreen(AppConfig);

impl Component for ShellScreen {
    fn id(&self) -> ComponentId {
        ComponentId::new("shell-screen")
    }

    fn render(&self, frame: &mut Frame<'_>, area: Rect, _: &AppState) {
        if self.0.show_header {
            frame.render_widget(
                Paragraph::new(self.0.title.as_str()),
                Rect {
                    height: area.height.min(1),
                    ..area
                },
            );
        }
        if self.0.show_footer && area.height > 1 {
            frame.render_widget(
                Paragraph::new("Esc or q to close"),
                Rect {
                    y: area.bottom() - 1,
                    height: 1,
                    ..area
                },
            );
        }
    }

    fn handle_event(&mut self, event: &Event, state: &mut AppState) -> EventOutcome {
        if matches!(event, Event::Key(key) if matches!(key.code, KeyEventCode::Esc | KeyEventCode::Char('q')))
        {
            state.running = false;
            EventOutcome::Consumed
        } else {
            EventOutcome::Ignored
        }
    }
}
use std::{env, io, path::PathBuf};

fn usage() {
    println!("Usage: quick-shelf CONFIG.toml");
    println!("For DEVdots, run devdots shelf or devdots config.");
}

fn main() -> io::Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [] => usage(),
        [flag] if flag == "--help" || flag == "-h" => usage(),
        [flag] if flag == "--version" || flag == "-V" => println!("quick-shelf {VERSION}"),
        [path] if !path.to_string_lossy().starts_with('-') => {
            let path = PathBuf::from(path);
            if !path.is_file() {
                return Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    "config file not found",
                ));
            }
            let config = AppConfig::load_from(path);
            let mut app = App::with_config(config.clone())?;
            app.add_component(Box::new(ShellScreen(config)));
            app.run()?;
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "run quick-shelf --help",
            ))
        }
    }
    Ok(())
}
