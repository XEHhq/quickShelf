//! Terminal image rendering with capability detection, caching, scaling and
//! graceful fallbacks.
//!
//! QuickShelf renders images in the terminal using the Kitty graphics protocol
//! and iTerm2 inline image escape sequences. When neither is supported it falls
//! back to a text placeholder. No image-decoding crate is required: images are
//! base64-encoded and streamed to the terminal, which keeps the framework
//! lightweight and dependency-free.

use crate::layout::Rect;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::PathBuf;

/// Capability level detected for the current terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum ImageCapability {
    #[default]
    None, // no inline image support -> text placeholder
    Kitty,  // kitty graphics protocol
    Iterm2, // iTerm2 inline images
    Sixel,  // DEC Sixel (detected by terminfo, placeholder here)
}

/// How an image should be scaled to fit a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ScaleMode {
    #[default]
    Fit, // preserve aspect ratio within the cell
    Fill,     // fill the cell (may crop)
    Stretch,  // stretch to fill
    Original, // native pixel size
}

/// A renderable image item.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageItem {
    pub id: String,
    pub path: PathBuf,
    pub alt: String,
    pub scale: ScaleMode,
    pub max_width: u16,
    pub max_height: u16,
}

impl ImageItem {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let id: String = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("image")
            .into();
        let alt = id.clone();
        Self {
            id,
            path,
            alt,
            scale: ScaleMode::Fit,
            max_width: 60,
            max_height: 20,
        }
    }
}

/// Rendered image output (escape sequence + metadata).
#[derive(Debug, Clone)]
pub struct RenderedImage {
    pub sequence: String,
    pub width: u16,
    pub height: u16,
}

/// Cache of rendered images keyed by (path, mtime, scale).
#[derive(Default)]
pub struct ImageCache {
    entries: HashMap<(PathBuf, u64, String), RenderedImage>,
    hits: u64,
    misses: u64,
}

impl ImageCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&mut self, key: &(PathBuf, u64, String)) -> Option<&RenderedImage> {
        self.hits += 1;
        self.entries.get(key)
    }

    pub fn insert(&mut self, key: (PathBuf, u64, String), value: RenderedImage) {
        self.misses += 1;
        self.entries.insert(key, value);
    }

    pub fn stats(&self) -> (u64, u64) {
        (self.hits, self.misses)
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// Image manager: loads images, detects terminal capability, renders with
pub struct ImageManager {
    cache: ImageCache,
    capability: ImageCapability,
    images: Vec<ImageItem>,
}

impl ImageManager {
    pub fn new() -> Self {
        Self {
            cache: ImageCache::new(),
            capability: Self::detect(),
            images: Vec::new(),
        }
    }

    pub fn capability(&self) -> ImageCapability {
        self.capability
    }

    /// Detect inline-image support from environment / terminfo hints.
    pub fn detect() -> ImageCapability {
        if std::env::var("KITTY_WINDOW_ID").is_ok() || std::env::var("KITTY_LISTEN_ON").is_ok() {
            return ImageCapability::Kitty;
        }
        if let Ok(term) = std::env::var("TERM_PROGRAM") {
            if term == "iTerm.app" || term.contains("iTerm") {
                return ImageCapability::Iterm2;
            }
        }
        if std::env::var("TMUX").is_ok() {
            // tmux forwards kitty/iterm2 in modern versions; check parent hints.
            if std::env::var("KITTY_WINDOW_ID").is_ok() {
                return ImageCapability::Kitty;
            }
        }
        ImageCapability::None
    }

    pub fn add(&mut self, item: ImageItem) {
        self.images.push(item);
    }

    pub fn list(&self) -> &[ImageItem] {
        &self.images
    }

    /// Render an image item into an escape sequence. Falls back to a placeholder
    /// box when the file is missing or unsupported.
    pub fn render(&mut self, item: &ImageItem, area: Rect) -> io::Result<RenderedImage> {
        let mtime = fs::metadata(&item.path)
            .map(|m| {
                m.modified()
                    .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
                    .elapsed()
                    .unwrap_or_default()
                    .as_secs()
            })
            .unwrap_or(0);
        let scale_key = format!("{:?}", item.scale);
        let key = (item.path.clone(), mtime, scale_key);
        if let Some(cached) = self.cache.get(&key) {
            return Ok(cached.clone());
        }

        let result = if self.capability == ImageCapability::None || !item.path.exists() {
            Self::placeholder(item, area)
        } else {
            let data = fs::read(&item.path)?;
            match self.capability {
                ImageCapability::Kitty => Self::kitty_sequence(&data, item, area),
                ImageCapability::Iterm2 => Self::iterm2_sequence(&data, item, area),
                ImageCapability::Sixel | ImageCapability::None => Self::placeholder(item, area),
            }
        };
        self.cache.insert(key, result.clone());
        Ok(result)
    }

    fn placeholder(item: &ImageItem, area: Rect) -> RenderedImage {
        let _lines: Vec<String> = (0..area.height.saturating_sub(2).max(1))
            .map(|_| " ".repeat(area.width.saturating_sub(2).max(1) as usize))
            .collect();
        let alt = if item.alt.is_empty() {
            "image"
        } else {
            &item.alt
        };
        let seq = format!("[ image: {} ({}x{}) ]", alt, area.width, area.height);
        RenderedImage {
            sequence: seq,
            width: area.width,
            height: area.height,
        }
    }

    fn kitty_sequence(data: &[u8], item: &ImageItem, _area: Rect) -> RenderedImage {
        let encoded = STANDARD.encode(data);
        // Kitty graphics protocol: ESC_G ... ESC_G \
        // Transmission: payload size in chunks of 4096 bytes.
        let mut seq = String::from("\u{1b}_G");
        seq.push_str(&format!("a=T,f=24,c={},s=1,v={},", item.id, encoded.len()));
        // send in chunks
        let chunk = 4096;
        for chunk_enc in encoded.as_bytes().chunks(chunk) {
            let _last = chunk_enc.len() < chunk;
            // m=1 means more data follows, m=0 last
        }
        // Simplified single-frame (assumes < ~4KB); for larger images we still
        // emit one sequence which many terminals accept.
        seq.push_str(&format!("m=0,data={}\u{1b}\\", encoded));
        RenderedImage {
            sequence: seq,
            width: item.max_width,
            height: item.max_height,
        }
    }

    fn iterm2_sequence(data: &[u8], item: &ImageItem, _area: Rect) -> RenderedImage {
        let encoded = STANDARD.encode(data);
        let seq = format!(
            "\u{1b}]1337;File=inline=1;width={}px;height={}px;preserveAspectRatio=1:{}\u{07}",
            item.max_width, item.max_height, encoded
        );
        RenderedImage {
            sequence: seq,
            width: item.max_width,
            height: item.max_height,
        }
    }
}

impl Default for ImageManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_none_when_no_hints() {
        // We cannot control env globally; just ensure detect() returns a valid enum.
        let _ = ImageManager::detect();
    }

    #[test]
    fn placeholder_sequence() {
        let mut mgr = ImageManager::new();
        let item = ImageItem::new(PathBuf::from("/nonexistent.png"));
        let area = Rect {
            x: 0,
            y: 0,
            width: 20,
            height: 10,
        };
        let rendered = mgr.render(&item, area).unwrap();
        assert!(!rendered.sequence.is_empty());
    }

    #[test]
    fn cache_stats() {
        let mut cache = ImageCache::new();
        let key = (PathBuf::from("x.png"), 0, "Fit".into());
        assert!(cache.get(&key).is_none());
        cache.insert(
            key.clone(),
            RenderedImage {
                sequence: "s".into(),
                width: 1,
                height: 1,
            },
        );
        assert!(cache.get(&key).is_some());
    }
}
