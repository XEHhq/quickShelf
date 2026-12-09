//! Flexible layout engine.
//!
//! Supports nested components, horizontal and vertical layouts, dynamic
//! sizing, padding, alignment, borders, and responsive terminal resizing.

pub use ratatui::layout::Alignment;
use ratatui::layout::Rect;

/// Direction of a layout container.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Direction {
    /// Stack widgets vertically (top to bottom).
    #[default]
    Vertical,
    /// Stack widgets horizontally (left to right).
    Horizontal,
}

/// Size constraint for a widget within a container.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Constraint {
    /// Percentage of the available space (0-100).
    Percentage(u16),
    /// Fixed length in terminal cells.
    Length(u16),
    /// Share remaining space proportionally (weight).
    Ratio(u32),
    /// Take at least this much, grow to fill available space.
    Min(u16),
}

/// Layout constraints describing how to split an area among widgets.
#[derive(Debug, Clone)]
pub struct Layout {
    pub direction: Direction,
    pub constraints: Vec<Constraint>,
}

impl Layout {
    pub fn vertical(constraints: impl Into<Vec<Constraint>>) -> Self {
        Self {
            direction: Direction::Vertical,
            constraints: constraints.into(),
        }
    }

    pub fn horizontal(constraints: impl Into<Vec<Constraint>>) -> Self {
        Self {
            direction: Direction::Horizontal,
            constraints: constraints.into(),
        }
    }

    /// Split an area into child rectangles according to the constraints.
    pub fn split(&self, area: Rect) -> Vec<Rect> {
        use ratatui::layout as rt;
        let direction = match self.direction {
            Direction::Horizontal => rt::Direction::Horizontal,
            Direction::Vertical => rt::Direction::Vertical,
        };
        let constraints = self.constraints.iter().map(|size| match *size {
            Constraint::Length(n) => rt::Constraint::Length(n),
            Constraint::Min(n) => rt::Constraint::Min(n),
            Constraint::Percentage(n) => rt::Constraint::Percentage(n.min(100)),
            Constraint::Ratio(n) => rt::Constraint::Fill(n.min(u16::MAX as u32) as u16),
        });
        rt::Layout::default()
            .direction(direction)
            .constraints(constraints)
            .split(area)
            .to_vec()
    }
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            direction: Direction::Vertical,
            constraints: Vec::new(),
        }
    }
}

/// Inner padding applied inside a container.
#[derive(Debug, Clone, Copy, Default)]
pub struct Padding {
    pub left: u16,
    pub right: u16,
    pub top: u16,
    pub bottom: u16,
}

impl Padding {
    pub fn uniform(n: u16) -> Self {
        Self {
            left: n,
            right: n,
            top: n,
            bottom: n,
        }
    }

    pub fn horizontal(n: u16) -> Self {
        Self {
            left: n,
            right: n,
            ..Default::default()
        }
    }

    pub fn vertical(n: u16) -> Self {
        Self {
            top: n,
            bottom: n,
            ..Default::default()
        }
    }
}

/// Shrink a rect by padding on all sides.
pub fn pad_rect(area: Rect, padding: Padding) -> Rect {
    Rect {
        x: area.x.saturating_add(padding.left),
        y: area.y.saturating_add(padding.top),
        width: area
            .width
            .saturating_sub(padding.left.saturating_add(padding.right)),
        height: area
            .height
            .saturating_sub(padding.top.saturating_add(padding.bottom)),
    }
}
