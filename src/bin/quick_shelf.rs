//! QuickShelf framework launcher.

use quickshelf::{App, AppConfig, VERSION};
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
            App::with_config(AppConfig::load_from(path))?.run()?;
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
