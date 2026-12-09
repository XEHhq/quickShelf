//! Layout system for QuickShelf.
//!
//! Provides constraint-based layout primitives (percent, ratio, length, fill, min)
//! plus alignment, padding, margin and border helpers used by containers and
//! components. Re-exports the ratatui layout types so application code can rely
//! on a single stable surface.

pub use ratatui::layout::{Alignment, Constraint, Direction, Rect};

/// Box model applied around a component's content area.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BoxModel {
    pub padding: u16,
    pub margin: u16,
    pub border: u16,
}

impl BoxModel {
    pub const fn none() -> Self {
        Self {
            padding: 0,
            margin: 0,
            border: 0,
        }
    }

    /// Return the inner rectangle after subtracting padding/margin/border from
    /// the given outer area. Values are clamped so the result is never negative.
    pub fn inner(&self, outer: Rect) -> Rect {
        let pad = self.padding.saturating_add(self.border);
        let margin = self.margin;
        let total = pad.saturating_add(margin);
        let x = outer.x.saturating_add(margin);
        let y = outer.y.saturating_add(margin);
        let width = outer.width.saturating_sub(total.saturating_mul(2));
        let height = outer.height.saturating_sub(total.saturating_mul(2));
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    /// Return the rectangle occupied by the border/padding frame itself.
    pub fn frame(&self, outer: Rect) -> Rect {
        let pad = self.padding.saturating_add(self.border);
        let x = outer.x.saturating_add(pad);
        let y = outer.y.saturating_add(pad);
        let width = outer.width.saturating_sub(pad.saturating_mul(2));
        let height = outer.height.saturating_sub(pad.saturating_mul(2));
        Rect {
            x,
            y,
            width,
            height,
        }
    }
}

/// Convenience builder for a vertical layout.
pub fn vertical(constraints: impl IntoIterator<Item = Constraint>) -> Layout {
    Layout::new(Direction::Vertical, constraints)
}

/// Convenience builder for a horizontal layout.
pub fn horizontal(constraints: impl IntoIterator<Item = Constraint>) -> Layout {
    Layout::new(Direction::Horizontal, constraints)
}

pub struct Layout {
    direction: Direction,
    constraints: Vec<Constraint>,
}

impl Layout {
    pub fn new(direction: Direction, constraints: impl IntoIterator<Item = Constraint>) -> Self {
        Self {
            direction,
            constraints: constraints.into_iter().collect(),
        }
    }

    pub fn split(&self, area: Rect) -> Vec<Rect> {
        let builder = ratatui::layout::Layout::default()
            .direction(self.direction)
            .constraints(self.constraints.clone());
        builder.split(area).to_vec()
    }
}

/// Split an area into N equal horizontal or vertical chunks.
pub fn split_eq(direction: Direction, count: u16, area: Rect) -> Vec<Rect> {
    if count == 0 {
        return Vec::new();
    }
    let constraint = Constraint::Ratio(1, count as u32);
    let constraints: Vec<Constraint> = (0..count).map(|_| constraint).collect();
    Layout::new(direction, constraints).split(area)
}

/// Center a rectangle of the given percentage within `area`.
pub fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vertical = ratatui::layout::Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100u16.saturating_sub(percent_y)) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100u16.saturating_sub(percent_y)) / 2),
        ])
        .split(area);
    ratatui::layout::Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100u16.saturating_sub(percent_x)) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100u16.saturating_sub(percent_x)) / 2),
        ])
        .split(vertical[1])[1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_model_inner_clamps() {
        let outer = Rect {
            x: 0,
            y: 0,
            width: 10,
            height: 10,
        };
        let m = BoxModel {
            padding: 5,
            margin: 5,
            border: 5,
        };
        let inner = m.inner(outer);
        assert_eq!(inner.width, 0);
        assert_eq!(inner.height, 0);
    }

    #[test]
    fn centered_rect_inside() {
        let area = Rect {
            x: 0,
            y: 0,
            width: 100,
            height: 50,
        };
        let r = centered_rect(50, 50, area);
        // centered rect should lie within the area and be roughly half size
        assert!(r.x >= area.x && r.x + r.width <= area.x + area.width);
        assert!(r.y >= area.y && r.y + r.height <= area.y + area.height);
        assert!(r.width <= area.width && r.height <= area.height);
    }
}
