//! Layout system for QuickShelf.
//!
//! Provides constraint-based layout primitives (percent, ratio, length, fill, min)
//! plus alignment, padding, margin and border helpers used by containers and
//! components. Re-exports the ratatui layout types so application code can rely
//! on a single stable surface.

pub use ratatui::layout::{Alignment, Constraint, Direction, Margin, Rect};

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

/// Frame around an application's independently measured main content.
#[derive(Debug, Clone, Copy, Default)]
pub struct MainContent {
    /// Space between the terminal edge and the frame.
    pub margin: Margin,
    /// Space inside the frame, including around the header and footer.
    pub padding: Margin,
    pub border: u16,
    pub header_rows: u16,
    pub footer_rows: u16,
}

#[derive(Debug, Clone, Copy)]
pub struct ContentAreas {
    /// Draw the frame and its title here.
    pub frame: Rect,
    pub header: Rect,
    /// Draw the logical content here. Its intrinsic size drives Flexible mode.
    pub main_content: Rect,
    pub footer: Rect,
}

impl MainContent {
    /// Additional terminal cells needed around the intrinsic content size.
    pub fn overhead(self) -> (u16, u16) {
        (
            self.margin
                .horizontal
                .saturating_add(self.padding.horizontal)
                .saturating_add(self.border)
                .saturating_mul(2),
            self.margin
                .vertical
                .saturating_add(self.padding.vertical)
                .saturating_add(self.border)
                .saturating_mul(2)
                .saturating_add(self.header_rows)
                .saturating_add(self.footer_rows),
        )
    }

    /// Use the same measurements for rendering, input targeting and window fit.
    pub fn split(self, area: Rect) -> ContentAreas {
        let frame_rows = self
            .border
            .saturating_mul(2)
            .saturating_add(self.header_rows)
            .saturating_add(self.footer_rows);
        let frame_columns = self.border.saturating_mul(2);
        // On a constrained viewport, spend the available space on the actual
        // controls and at least one content row before reserving breathing room.
        let inset = |area: Rect, margin: Margin, columns: u16, rows: u16| {
            area.inner(Margin::new(
                margin
                    .horizontal
                    .min(area.width.saturating_sub(columns.saturating_add(1)) / 2),
                margin
                    .vertical
                    .min(area.height.saturating_sub(rows.saturating_add(1)) / 2),
            ))
        };
        let frame = inset(area, self.margin, frame_columns, frame_rows);
        let body = inset(frame, Margin::new(self.border, self.border), 0, 0);
        let inner = inset(
            body,
            self.padding,
            0,
            self.header_rows.saturating_add(self.footer_rows),
        );
        let header = self.header_rows.min(inner.height.saturating_sub(1));
        let footer = self
            .footer_rows
            .min(inner.height.saturating_sub(header).saturating_sub(1));
        let rows = inner.height - header - footer;
        ContentAreas {
            frame,
            header: Rect {
                height: header,
                ..inner
            },
            main_content: Rect {
                y: inner.y.saturating_add(header),
                height: rows,
                ..inner
            },
            footer: Rect {
                y: inner.bottom().saturating_sub(footer),
                height: footer,
                ..inner
            },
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
    fn main_content_excludes_frame_controls_and_spacing() {
        let layout = MainContent {
            margin: Margin::new(2, 1),
            padding: Margin::new(2, 1),
            border: 1,
            header_rows: 3,
            footer_rows: 1,
        };
        assert_eq!(layout.overhead(), (10, 10));
        let areas = layout.split(Rect::new(4, 5, 70, 17));
        assert_eq!(areas.frame, Rect::new(6, 6, 66, 15));
        assert_eq!(areas.header, Rect::new(9, 8, 60, 3));
        assert_eq!(areas.main_content, Rect::new(9, 11, 60, 7));
        assert_eq!(areas.footer, Rect::new(9, 18, 60, 1));

        let cramped = layout.split(Rect::new(0, 0, 40, 9));
        assert!(cramped.main_content.height >= 1);
        assert!(cramped.footer.bottom() <= 9);
        assert_eq!(layout.split(Rect::ZERO).main_content, Rect::ZERO);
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
