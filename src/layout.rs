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
        match self.direction {
            Direction::Vertical => split_vertical(area, &self.constraints),
            Direction::Horizontal => split_horizontal(area, &self.constraints),
        }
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

fn split_vertical(area: Rect, constraints: &[Constraint]) -> Vec<Rect> {
    let total_weight: u32 = constraints
        .iter()
        .filter_map(|c| match c {
            Constraint::Ratio(w) => Some(*w),
            _ => None,
        })
        .sum();
    let fixed: u16 = constraints
        .iter()
        .filter_map(|c| match c {
            Constraint::Length(l) => Some(*l),
            Constraint::Min(m) => Some(*m),
            _ => None,
        })
        .sum::<u16>()
        .clamp(0, area.height);

    let mut remaining = area.height.saturating_sub(fixed);
    let mut result = Vec::with_capacity(constraints.len());
    let mut y = area.y;

    for constraint in constraints {
        let height = match constraint {
            Constraint::Percentage(p) => ((area.height as f32) * (*p as f32 / 100.0)) as u16,
            Constraint::Length(l) => *l,
            Constraint::Ratio(w) if total_weight > 0 => {
                ((remaining as f32) * (*w as f32 / total_weight as f32)) as u16
            }
            Constraint::Min(m) => *m,
            Constraint::Ratio(_) => 0,
        };
        let height = height.clamp(0, remaining);
        result.push(Rect {
            x: area.x,
            y,
            width: area.width,
            height,
        });
        y = y.saturating_add(height);
        remaining = remaining.saturating_sub(height);
    }
    result
}

fn split_horizontal(area: Rect, constraints: &[Constraint]) -> Vec<Rect> {
    let total_weight: u32 = constraints
        .iter()
        .filter_map(|c| match c {
            Constraint::Ratio(w) => Some(*w),
            _ => None,
        })
        .sum();
    let fixed: u16 = constraints
        .iter()
        .filter_map(|c| match c {
            Constraint::Length(l) => Some(*l),
            Constraint::Min(m) => Some(*m),
            _ => None,
        })
        .sum::<u16>()
        .clamp(0, area.width);

    let mut remaining = area.width.saturating_sub(fixed);
    let mut result = Vec::with_capacity(constraints.len());
    let mut x = area.x;

    for constraint in constraints {
        let width = match constraint {
            Constraint::Percentage(p) => ((area.width as f32) * (*p as f32 / 100.0)) as u16,
            Constraint::Length(l) => *l,
            Constraint::Ratio(w) if total_weight > 0 => {
                ((remaining as f32) * (*w as f32 / total_weight as f32)) as u16
            }
            Constraint::Min(m) => *m,
            Constraint::Ratio(_) => 0,
        };
        let width = width.clamp(0, remaining);
        result.push(Rect {
            x,
            y: area.y,
            width,
            height: area.height,
        });
        x = x.saturating_add(width);
        remaining = remaining.saturating_sub(width);
    }
    result
}

/// Shrink a rect by padding on all sides.
pub fn pad_rect(area: Rect, padding: Padding) -> Rect {
    Rect {
        x: area.x.saturating_add(padding.left),
        y: area.y.saturating_add(padding.top),
        width: area.width.saturating_sub(padding.left.saturating_add(padding.right)),
        height: area.height.saturating_sub(padding.top.saturating_add(padding.bottom)),
    }
}
