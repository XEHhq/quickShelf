use anyhow::{bail, Result};
use quick_shelf::{
    document::{Definition, DocumentApp},
    Runtime, Theme,
};
use std::path::{Path, PathBuf};
fn main() -> Result<()> {
    let mut files = Vec::new();
    let mut commands = false;
    let mut check = false;
    for (i, arg) in std::env::args().skip(1).enumerate() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!("QuickShelf\nquick-shelf [run|check] [--allow-commands] [FILE.json ...]\nF6 switches applications. check validates definitions without executing actions.");
                return Ok(());
            }
            "--version" | "-v" => {
                println!("quick-shelf {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "run" if i == 0 => {}
            "check" if i == 0 => check = true,
            "--allow-commands" => commands = true,
            _ if arg.starts_with('-') => bail!("unknown option {arg}"),
            _ => files.push(arg),
        }
    }
    if check {
        if files.is_empty() {
            bail!("check requires an application path");
        }
        for file in files {
            DocumentApp::validate_file(Path::new(&file))?;
        }
        return Ok(());
    }
    let mut apps = Vec::new();
    for file in files {
        apps.push(DocumentApp::load(Path::new(&file), commands)?);
    }
    if apps.is_empty() {
        let def: Definition = serde_json::from_str(include_str!("../examples/welcome.json"))?;
        apps.push(DocumentApp::new(
            def,
            PathBuf::from("."),
            dirs::state_dir().unwrap_or_default().join("quick-shelf"),
            false,
        )?);
    }
    let mut runtime = Runtime::new(Theme::default())?;
    for app in apps {
        runtime.register(Box::new(app));
    }
    runtime.run()?;
    Ok(())
}
