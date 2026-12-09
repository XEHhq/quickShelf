//! Image-container infrastructure for terminal image browsing and rendering.
//!
//! This module abstracts terminal image-rendering capabilities so that image
//! browsing applications (such as the DevDots Image Shelf) do not depend on a
//! single terminal emulator's image protocol. It detects terminal support and
//! provides graceful fallbacks when image rendering is unavailable.

use crate::images::ImageItem;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Terminal image-rendering protocols, ordered from most to least capable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageProtocol {
    /// No image rendering supported; fall back to text/thumbnails.
    None,
    /// Half-block character thumbnails rendered in the terminal grid.
    HalfBlock,
    /// Kitty graphics protocol.
    Kitty,
    /// iTerm2 inline images.
    ITerm2,
    /// Sixel graphics.
    Sixel,
}

impl Default for ImageProtocol {
    fn default() -> Self {
        ImageProtocol::None
    }
}

impl ImageProtocol {
    /// Human-readable name of the protocol.
    pub fn name(self) -> &'static str {
        match self {
            ImageProtocol::None => "none",
            ImageProtocol::HalfBlock => "halfblock",
            ImageProtocol::Kitty => "kitty",
            ImageProtocol::ITerm2 => "iterm2",
            ImageProtocol::Sixel => "sixel",
        }
    }

    /// Whether this protocol can render actual image pixels (not text).
    pub fn renders_pixels(self) -> bool {
        matches!(
            self,
            ImageProtocol::Kitty | ImageProtocol::ITerm2 | ImageProtocol::Sixel
        )
    }
}

/// Detected terminal image capabilities.
#[derive(Debug, Clone, Default)]
pub struct ImageCapabilities {
    /// Best supported protocol.
    pub protocol: ImageProtocol,
    /// Maximum image width in terminal cells (protocol-dependent).
    pub max_width_cells: u16,
    /// Maximum image height in terminal cells.
    pub max_height_cells: u16,
    /// Whether inline images can be displayed alongside text.
    pub inline: bool,
}

/// Detect terminal image-rendering capabilities from the environment.
///
/// Inspects `$TERM`, `$TERMINAL`, `$KITTY_WINDOW_ID`, `$ITERM_SESSION_ID`,
/// `$COLORTERM`, and `$VTE_VERSION` to pick the best available protocol.
pub fn detect_image_capabilities() -> ImageCapabilities {
    let term = std::env::var("TERM").unwrap_or_default();
    let terminal = std::env::var("TERMINAL").unwrap_or_default();
    let kitty = std::env::var("KITTY_WINDOW_ID").is_ok();
    let iterm = std::env::var("ITERM_SESSION_ID").is_ok();
    let sixel = std::env::var("TERM")
        .map(|t| t.contains("sixel"))
        .unwrap_or(false);

    let (protocol, inline) = if term == "dumb" {
        (ImageProtocol::None, false)
    } else if std::env::var_os("TMUX").is_some() || term.starts_with("screen") {
        (ImageProtocol::HalfBlock, false)
    } else if kitty || term.contains("kitty") {
        (ImageProtocol::Kitty, true)
    } else if iterm {
        (ImageProtocol::ITerm2, true)
    } else if sixel {
        (ImageProtocol::Sixel, true)
    } else {
        // Half-block thumbnails work in any terminal with Unicode support.
        (ImageProtocol::HalfBlock, false)
    };

    // Reasonable default cell bounds; applications can refine these.
    let (max_w, max_h) = match terminal.as_str() {
        "kitty" => (200, 100),
        _ => (120, 60),
    };

    ImageCapabilities {
        protocol,
        max_width_cells: max_w,
        max_height_cells: max_h,
        inline,
    }
}

/// Abstraction for rendering an image into a terminal area.
///
/// Implementations are free to use protocol-specific escape sequences or
/// fall back to half-block character thumbnails.
pub trait ImageRenderer: Send + Sync {
    /// Render the image at `path` into the given terminal area.
    fn render(&mut self, path: &Path, area: ratatui::layout::Rect, frame: &mut ratatui::Frame);

    /// The protocol this renderer uses.
    fn protocol(&self) -> ImageProtocol;

    /// Preferred image dimensions for a given area, in pixels.
    fn preferred_size(&self, area: ratatui::layout::Rect) -> (u32, u32) {
        // Each terminal cell is roughly 2 half-block rows tall.
        let w = area.width.max(1) as u32 * 8;
        let h = area.height.max(1) as u32 * 16;
        (w, h)
    }
}

/// Half-block fallback renderer that works in any terminal.
pub struct HalfBlockRenderer;

impl Default for HalfBlockRenderer {
    fn default() -> Self {
        Self
    }
}

impl ImageRenderer for HalfBlockRenderer {
    fn render(&mut self, path: &Path, area: ratatui::layout::Rect, frame: &mut ratatui::Frame) {
        let cols = area.width.saturating_sub(2).max(1);
        let rows = area.height.saturating_sub(2).max(1);
        let thumb = crate::images::ImageManager::generate_halfblock_thumbnail(path, cols, rows);
        let start_x = area.x + 1;
        let start_y = area.y + 1;
        for (r_idx, line) in thumb.iter().enumerate() {
            let y = start_y.saturating_add(r_idx as u16);
            if y >= area.y.saturating_add(area.height).saturating_sub(1) {
                break;
            }
            let spans: Vec<ratatui::text::Span> = line
                .iter()
                .map(|(ch, fg, bg)| {
                    ratatui::text::Span::styled(
                        ch.to_string(),
                        ratatui::style::Style::default().fg(*fg).bg(*bg),
                    )
                })
                .collect();
            let width = area.width.saturating_sub(2).min(line.len() as u16);
            if width == 0 {
                continue;
            }
            let para = ratatui::widgets::Paragraph::new(ratatui::text::Line::from(spans));
            frame.render_widget(
                para,
                ratatui::layout::Rect {
                    x: start_x,
                    y,
                    width,
                    height: 1,
                },
            );
        }
    }

    fn protocol(&self) -> ImageProtocol {
        ImageProtocol::HalfBlock
    }
}

/// Caches the decoded source and lets ratatui-image re-encode only on resize.
struct ProtocolRenderer {
    picker: ratatui_image::picker::Picker,
    protocol: ImageProtocol,
    path: std::path::PathBuf,
    cached: Option<ratatui_image::protocol::StatefulProtocol>,
}
impl ProtocolRenderer {
    fn new(protocol: ImageProtocol) -> Self {
        use ratatui_image::picker::{Picker, ProtocolType};
        let mut picker = Picker::from_fontsize((8, 16));
        picker.set_protocol_type(match protocol {
            ImageProtocol::Kitty => ProtocolType::Kitty,
            ImageProtocol::ITerm2 => ProtocolType::Iterm2,
            ImageProtocol::Sixel => ProtocolType::Sixel,
            _ => ProtocolType::Halfblocks,
        });
        Self {
            picker,
            protocol,
            path: Default::default(),
            cached: None,
        }
    }
}
impl ImageRenderer for ProtocolRenderer {
    fn protocol(&self) -> ImageProtocol {
        self.protocol
    }
    fn render(&mut self, path: &Path, area: ratatui::layout::Rect, frame: &mut ratatui::Frame) {
        if self.protocol == ImageProtocol::None {
            frame.render_widget(
                ratatui::widgets::Paragraph::new(
                    path.file_name().unwrap_or_default().to_string_lossy(),
                ),
                area,
            );
            return;
        }
        if self.path != path {
            self.path = path.into();
            self.cached = image::open(path)
                .ok()
                .map(|image| self.picker.new_resize_protocol(image));
        }
        if let Some(state) = self.cached.as_mut() {
            frame.render_stateful_widget(ratatui_image::StatefulImage::new(), area, state);
        } else {
            frame.render_widget(
                ratatui::widgets::Paragraph::new("Preview unavailable"),
                area,
            );
        }
    }
}

/// Container that manages image rendering with capability detection and
/// fallback. Applications hold one of these and delegate rendering to it.
pub struct ImageContainer {
    capabilities: ImageCapabilities,
    renderer: Box<dyn ImageRenderer>,
}

impl Default for ImageContainer {
    fn default() -> Self {
        Self::new()
    }
}

impl ImageContainer {
    /// Create a container with auto-detected terminal capabilities.
    pub fn new() -> Self {
        let capabilities = detect_image_capabilities();
        let renderer = Box::new(ProtocolRenderer::new(capabilities.protocol));
        Self {
            capabilities,
            renderer,
        }
    }

    /// Create a container with a specific renderer.
    pub fn with_renderer(renderer: Box<dyn ImageRenderer>) -> Self {
        let capabilities = detect_image_capabilities();
        Self {
            capabilities,
            renderer,
        }
    }

    /// Detected capabilities.
    pub fn capabilities(&self) -> &ImageCapabilities {
        &self.capabilities
    }

    /// Render an image item into the given area.
    pub fn render(
        &mut self,
        item: &ImageItem,
        area: ratatui::layout::Rect,
        frame: &mut ratatui::Frame,
    ) {
        let path = std::path::Path::new(&item.path);
        self.renderer.render(path, area, frame);
    }

    /// Render an arbitrary path.
    pub fn render_path(
        &mut self,
        path: &Path,
        area: ratatui::layout::Rect,
        frame: &mut ratatui::Frame,
    ) {
        self.renderer.render(path, area, frame);
    }

    /// Preferred image size for the given area.
    pub fn preferred_size(&self, area: ratatui::layout::Rect) -> (u32, u32) {
        self.renderer.preferred_size(area)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_capabilities() {
        let caps = detect_image_capabilities();
        // Half-block is always available as a minimum.
        assert!(caps.max_width_cells > 0);
    }

    #[test]
    fn halfblock_renderer_protocol() {
        let r = HalfBlockRenderer;
        assert_eq!(r.protocol(), ImageProtocol::HalfBlock);
        assert!(!r.protocol().renders_pixels());
    }

    #[test]
    fn renderers_handle_resize_and_missing_files() {
        use ratatui::{backend::TestBackend, Terminal};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sample.png");
        image::RgbImage::from_pixel(16, 16, image::Rgb([200, 40, 20]))
            .save(&path)
            .unwrap();
        for protocol in [
            ImageProtocol::None,
            ImageProtocol::HalfBlock,
            ImageProtocol::ITerm2,
            ImageProtocol::Sixel,
            ImageProtocol::Kitty,
        ] {
            let mut renderer = ProtocolRenderer::new(protocol);
            let mut terminal = Terminal::new(TestBackend::new(30, 10)).unwrap();
            for width in [8, 16] {
                terminal
                    .draw(|frame| {
                        renderer.render(&path, ratatui::layout::Rect::new(0, 0, width, 8), frame)
                    })
                    .unwrap();
                assert!(terminal.backend().buffer().content.iter().any(|cell| cell.symbol()!=" " || cell.bg!=ratatui::style::Color::Reset),"{protocol:?}");
            }
            terminal
                .draw(|frame| renderer.render(&dir.path().join("missing"), frame.area(), frame))
                .unwrap();
        }
    }

    #[test]
    fn image_protocol_names() {
        assert_eq!(ImageProtocol::None.name(), "none");
        assert_eq!(ImageProtocol::HalfBlock.name(), "halfblock");
        assert_eq!(ImageProtocol::Kitty.name(), "kitty");
        assert_eq!(ImageProtocol::ITerm2.name(), "iterm2");
        assert_eq!(ImageProtocol::Sixel.name(), "sixel");
    }
}
