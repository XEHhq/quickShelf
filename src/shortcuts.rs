//! Shortcut (application launcher) management.
//!
//! Shortcuts describe launchable actions (name, command, optional icon/path).
//! They are loaded from a JSON file and can be extended at runtime.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Shortcut {
    pub id: String,
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub working_dir: Option<PathBuf>,
    pub icon: Option<String>,
}

impl Default for Shortcut {
    fn default() -> Self {
        Self {
            id: "".into(),
            name: "Unnamed".into(),
            command: "".into(),
            args: Vec::new(),
            working_dir: None,
            icon: None,
        }
    }
}

#[derive(Default)]
pub struct ShortcutManager {
    shortcuts: Vec<Shortcut>,
    by_id: HashMap<String, usize>,
    file: PathBuf,
}

impl ShortcutManager {
    pub fn load() -> Self {
        let file = dirs::data_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("quickshelf")
            .join("shortcuts.json");
        let mut mgr = Self {
            shortcuts: Vec::new(),
            by_id: HashMap::new(),
            file: file.clone(),
        };
        if let Ok(content) = fs::read_to_string(&file) {
            if let Ok(list) = serde_json::from_str::<Vec<Shortcut>>(&content) {
                for (i, s) in list.iter().enumerate() {
                    mgr.by_id.insert(s.id.clone(), i);
                }
                mgr.shortcuts = list;
            }
        }
        if mgr.shortcuts.is_empty() {
            mgr.shortcuts = vec![
                Shortcut {
                    id: "terminal".into(),
                    name: "Terminal".into(),
                    command: "sh".into(),
                    args: vec![],
                    working_dir: None,
                    icon: None,
                },
                Shortcut {
                    id: "editor".into(),
                    name: "Editor".into(),
                    command: "nano".into(),
                    args: vec![],
                    working_dir: None,
                    icon: None,
                },
            ];
        }
        mgr
    }

    pub fn list(&self) -> &[Shortcut] {
        &self.shortcuts
    }

    pub fn find(&self, id: &str) -> Option<&Shortcut> {
        self.by_id.get(id).map(|&i| &self.shortcuts[i])
    }

    pub fn add(&mut self, shortcut: Shortcut) {
        if let Some(&i) = self.by_id.get(&shortcut.id) {
            self.shortcuts[i] = shortcut;
        } else {
            let i = self.shortcuts.len();
            self.by_id.insert(shortcut.id.clone(), i);
            self.shortcuts.push(shortcut);
        }
        let _ = self.save();
    }

    pub fn remove(&mut self, id: &str) -> bool {
        if let Some(i) = self.by_id.remove(id) {
            if i < self.shortcuts.len() {
                self.shortcuts.remove(i);
                // rebuild indices
                self.by_id.clear();
                for (i, s) in self.shortcuts.iter().enumerate() {
                    self.by_id.insert(s.id.clone(), i);
                }
                let _ = self.save();
                return true;
            }
        }
        false
    }

    pub fn save(&self) -> io::Result<()> {
        if let Some(parent) = self.file.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let content = serde_json::to_string_pretty(&self.shortcuts)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        fs::write(&self.file, content)?;
        Ok(())
    }

    /// Execute a shortcut by id using a controlled external command.
    pub fn execute(&self, id: &str) -> io::Result<std::process::Child> {
        let shortcut = self.find(id).ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, format!("shortcut {id} not found"))
        })?;
        let mut cmd = std::process::Command::new(&shortcut.command);
        cmd.args(&shortcut.args);
        if let Some(dir) = &shortcut.working_dir {
            cmd.current_dir(dir);
        }
        cmd.spawn()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn add_find_remove() {
        let mut mgr = ShortcutManager {
            shortcuts: Vec::new(),
            by_id: HashMap::new(),
            file: std::env::temp_dir().join("qs-shortcuts-test.json"),
        };
        mgr.add(Shortcut {
            id: "a".into(),
            name: "A".into(),
            command: "true".into(),
            args: vec![],
            working_dir: None,
            icon: None,
        });
        assert!(mgr.find("a").is_some());
        assert!(mgr.remove("a"));
        assert!(mgr.find("a").is_none());
        let _ = fs::remove_file(&mgr.file);
    }
}
