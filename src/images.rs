use crate::config::{images_dir, images_file};
use image::imageops::FilterType;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImageItem {
    pub id: String,
    pub name: String,
    pub path: String,
    pub added_at: u64,
    pub width: i32,
    pub height: i32,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Default)]
pub struct ImageManager {
    images: Vec<ImageItem>,
}

impl ImageManager {
    pub fn load() -> Self {
        let path = images_file();
        if path.exists() {
            if let Ok(content) = fs::read_to_string(&path) {
                if let Ok(mut list) = serde_json::from_str::<Vec<ImageItem>>(&content) {
                    list.retain(|img| Path::new(&img.path).exists());
                    return Self { images: list };
                }
            }
        }
        let mgr = Self { images: Vec::new() };
        let _ = mgr.save();
        mgr
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let path = images_file();
        let json = serde_json::to_string_pretty(&self.images)?;
        fs::write(path, json)?;
        Ok(())
    }

    pub fn list(&self) -> &[ImageItem] {
        &self.images
    }

    pub fn count(&self) -> usize {
        self.images.len()
    }

    pub fn is_image_path(path: &Path) -> bool {
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            let lower = ext.to_lowercase();
            matches!(
                lower.as_str(),
                "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg" | "bmp" | "avif" | "ico"
            )
        } else {
            false
        }
    }

    pub fn add_from_path(&mut self, source_path: &Path) -> Result<ImageItem, Box<dyn std::error::Error>> {
        if !source_path.exists() {
            return Err(format!("File does not exist: {}", source_path.display()).into());
        }

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let filename = source_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("image.png");

        let ext = source_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("png");

        let dest_filename = format!("{}_{}.{}", now, sanitize_filename(filename), ext);
        let dest_path = images_dir().join(&dest_filename);

        fs::copy(source_path, &dest_path)?;

        let size_bytes = fs::metadata(&dest_path).map(|m| m.len()).unwrap_or(0);
        let (width, height) = match image_dimensions(&dest_path) {
            Some((w, h)) => (w as i32, h as i32),
            None => (0, 0),
        };

        let item = ImageItem {
            id: format!("img_{}", now),
            name: filename.to_string(),
            path: dest_path.to_string_lossy().to_string(),
            added_at: now,
            width,
            height,
            size_bytes,
        };

        self.images.insert(0, item.clone());
        let _ = self.save();
        Ok(item)
    }

    pub fn remove(&mut self, id: &str) -> bool {
        if let Some(pos) = self.images.iter().position(|img| img.id == id) {
            let removed = self.images.remove(pos);
            let _ = fs::remove_file(&removed.path);
            let _ = self.save();
            return true;
        }
        false
    }

    pub fn move_item(&mut self, from: usize, to: usize) -> bool {
        if from >= self.images.len() || to >= self.images.len() || from == to {
            return false;
        }
        let item = self.images.remove(from);
        self.images.insert(to, item);
        let _ = self.save();
        true
    }

    pub fn clear_all(&mut self) {
        for img in &self.images {
            let _ = fs::remove_file(&img.path);
        }
        self.images.clear();
        let _ = self.save();
    }

    pub fn copy_image_to_clipboard(path: &Path) {
        let _ = Command::new("wl-copy")
            .arg("--type")
            .arg("image/png")
            .stdin(fs::File::open(path).unwrap_or_else(|_| fs::File::open("/dev/null").unwrap()))
            .spawn();
    }

    pub fn copy_path_to_clipboard(path: &Path) {
        let p_str = path.to_string_lossy().to_string();
        let _ = Command::new("wl-copy").arg(&p_str).spawn();
    }

    pub fn open_image(path: &Path) {
        let _ = open::that(path);
    }

    pub fn start_external_drag(path: &Path, is_image: bool) -> String {
        if !path.exists() {
            return format!("Drag failed: file not found: {}", path.display());
        }

        let abs_path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let uri = format!("file://{}", abs_path.to_string_lossy());

        let _ = Command::new("wl-copy")
            .arg("--type")
            .arg("text/uri-list")
            .arg(&uri)
            .spawn();

        if is_image {
            Self::copy_image_to_clipboard(&abs_path);
        }

        let drag_tools = ["ripdrag", "dragon", "dragon-drop"];
        for tool in drag_tools {
            if let Ok(path_var) = std::env::var("PATH") {
                for dir in path_var.split(':') {
                    let bin = Path::new(dir).join(tool);
                    if bin.is_file() {
                        let _ = Command::new(tool)
                            .arg("-x")
                            .arg("-A")
                            .arg(&abs_path)
                            .spawn();
                        return format!("Dragging via {} (or paste with Ctrl+V)", tool);
                    }
                }
            }
        }

        "Copied to clipboard (Ctrl+V into any app; install ripdrag or dragon for direct drag)".to_string()
    }

    /// Generate a half-block thumbnail for terminal display using `image`.
    pub fn generate_halfblock_thumbnail(
        path: &Path,
        cols: u16,
        rows: u16,
    ) -> Vec<Vec<(char, ratatui::style::Color, ratatui::style::Color)>> {
        let mut result = Vec::new();

        let img = match image::ImageReader::open(path) {
            Ok(reader) => match reader.decode() {
                Ok(img) => img,
                Err(_) => return result,
            },
            Err(_) => return result,
        };

        // Each terminal cell shows two pixel rows (top/bottom half-blocks).
        let target_width = cols as u32;
        let target_height = (rows * 2) as u32;
        let resized = img.resize_exact(target_width, target_height, FilterType::Triangle);
        let rgb = resized.to_rgb8();
        let (width, height) = rgb.dimensions();

        for y in (0..height).step_by(2) {
            let mut line = Vec::with_capacity(width as usize);
            for x in 0..width {
                let top = rgb.get_pixel(x, y);
                let bottom = if y + 1 < height {
                    rgb.get_pixel(x, y + 1)
                } else {
                    top
                };
                let top_color = ratatui::style::Color::Rgb(top[0], top[1], top[2]);
                let bottom_color = ratatui::style::Color::Rgb(bottom[0], bottom[1], bottom[2]);
                // Lower half block (▄): top pixel as foreground, bottom as background.
                line.push(('▄', top_color, bottom_color));
            }
            result.push(line);
        }

        result
    }
}

/// Read image dimensions without fully decoding the pixel data.
fn image_dimensions(path: &Path) -> Option<(u32, u32)> {
    image::ImageReader::open(path)
        .ok()?
        .into_dimensions()
        .ok()
}

fn sanitize_filename(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
        .collect::<String>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_supported_image_extensions() {
        assert!(ImageManager::is_image_path(Path::new("photo.png")));
        assert!(ImageManager::is_image_path(Path::new("photo.JPG")));
        assert!(ImageManager::is_image_path(Path::new("image.webp")));
        assert!(ImageManager::is_image_path(Path::new("vector.svg")));
        assert!(!ImageManager::is_image_path(Path::new("document.pdf")));
        assert!(!ImageManager::is_image_path(Path::new("script.sh")));
    }

    #[test]
    fn sanitizes_file_names() {
        assert_eq!(sanitize_filename("my photo (1)!.png"), "myphoto1png");
        assert_eq!(sanitize_filename("valid-name_123"), "valid-name_123");
    }
}
