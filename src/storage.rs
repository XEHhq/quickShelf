//! TOML storage shared by interactive applications and their CLI entry points.

use serde::{de::DeserializeOwned, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

/// Load an existing document, using defaults only when the file is missing.
pub fn load<T: Default + DeserializeOwned>(path: &Path) -> io::Result<T> {
    match fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text).map_err(|error| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{}: {error}", path.display()),
            )
        }),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(T::default()),
        Err(error) => Err(error),
    }
}

/// Update a document under an exclusive lock and atomically replace it on success.
pub fn update<T, R>(path: &Path, change: impl FnOnce(&mut T) -> io::Result<R>) -> io::Result<R>
where
    T: Default + DeserializeOwned + Serialize,
{
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }

    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path.with_added_extension("lock"))?;
    lock.lock()?;

    let mut state = load(path)?;
    let result = change(&mut state)?;
    let text = toml::to_string_pretty(&state).map_err(io::Error::other)?;
    let temporary = path.with_added_extension("new");
    // A previous process may have stopped between writing and renaming.
    match fs::remove_file(&temporary) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let write = file
        .write_all(text.as_bytes())
        .and_then(|()| file.sync_all())
        .and_then(|()| fs::rename(&temporary, path));
    if write.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    write?;
    Ok(result)
}
