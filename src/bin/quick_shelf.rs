//! QuickShelf CLI entry point.
//!
//! Usage: quick-shelf [config.toml]
//!
//! Runs a config-driven QuickShelf application. Without a config file it uses
//! the default application configuration.

use quickshelf::{App, AppConfig};
use std::env;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let mut app = if let Some(path) = args.get(1) {
        App::with_config(AppConfig::load_from(std::path::PathBuf::from(path)))?
    } else {
        App::new()?
    };
    // Default app just runs an empty container until quit.
    app.run()
}
