//! Solid windows keep their host size. Flexible windows fit the axes an app assigns.

use std::{
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WindowMode {
    #[default]
    Solid,
    Flexible,
}

impl WindowMode {
    /// The explicit mode takes precedence over the legacy boolean flag.
    pub fn from_env() -> Self {
        match std::env::var("QUICKSHELF_WINDOW_MODE").ok().as_deref() {
            Some("flexible") => Self::Flexible,
            Some(_) => Self::Solid,
            None if std::env::var("QUICKSHELF_FLEXIBLE").ok().as_deref() == Some("true") => {
                Self::Flexible
            }
            None => Self::Solid,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FitAxis {
    #[default]
    Fixed,
    Content {
        min: u16,
        max: u16,
    },
}

impl FitAxis {
    fn cells(self, content: u16) -> Option<u16> {
        match self {
            Self::Fixed => None,
            Self::Content { min, max } => {
                let min = min.max(1);
                Some(content.clamp(min, max.max(min)))
            }
        }
    }
}

type SizeRequest = (Option<u16>, Option<u16>);

pub struct FlexibleWindow {
    socket: String,
    window: String,
    applied: Option<SizeRequest>,
    pending: Option<(Child, SizeRequest)>,
    retry_after: Option<Instant>,
}

impl FlexibleWindow {
    /// Discover the dedicated Kitty host. Solid mode, inline sessions and
    /// unsupported terminals do not issue resize requests.
    pub fn from_env() -> Option<Self> {
        if WindowMode::from_env() != WindowMode::Flexible {
            return None;
        }
        let socket = std::env::var("QUICKSHELF_RESIZE_SOCKET").ok()?;
        let window = std::env::var("KITTY_WINDOW_ID").ok()?;
        if !socket.starts_with("unix:/") || window.parse::<u64>().ok()? == 0 {
            return None;
        }
        Some(Self {
            socket,
            window,
            applied: None,
            pending: None,
            retry_after: None,
        })
    }

    /// Fit one or both axes to the measured content, in terminal cells.
    /// Call after rendering, passing the desired size before viewport clipping.
    pub fn fit(&mut self, content: (u16, u16), width: FitAxis, height: FitAxis) {
        if let Some((child, size)) = &mut self.pending {
            match child.try_wait() {
                Ok(None) => return,
                Ok(Some(status)) if status.success() => self.applied = Some(*size),
                _ => self.retry_after = Some(Instant::now() + Duration::from_secs(1)),
            }
            self.pending = None;
        }
        let size = (width.cells(content.0), height.cells(content.1));
        if size == (None, None)
            || self.applied == Some(size)
            || self.retry_after.is_some_and(|until| Instant::now() < until)
        {
            return;
        }
        let mut command = Command::new("timeout");
        command.args([
            "--kill-after=1s",
            "2s",
            "kitten",
            "@",
            "--to",
            &self.socket,
            "resize-os-window",
            "--match",
            &format!("id:{}", self.window),
            "--unit",
            "cells",
        ]);
        if let Some(columns) = size.0 {
            command.args(["--width", &columns.to_string()]);
        }
        if let Some(rows) = size.1 {
            command.args(["--height", &rows.to_string()]);
        }
        match command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(child) => {
                self.pending = Some((child, size));
                self.retry_after = None;
            }
            Err(_) => self.retry_after = Some(Instant::now() + Duration::from_secs(1)),
        }
    }

    /// Fit only the height of the window.
    pub fn fit_rows(&mut self, content_rows: u16, min: u16, max: u16) {
        self.fit(
            (0, content_rows),
            FitAxis::Fixed,
            FitAxis::Content { min, max },
        );
    }
}

impl Drop for FlexibleWindow {
    fn drop(&mut self) {
        if let Some((mut child, _)) = self.pending.take() {
            // A bounded helper may be in flight when the application closes.
            let _ = child.try_wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::FitAxis;

    #[test]
    fn resolves_fixed_and_content_axes_independently() {
        assert_eq!(FitAxis::Fixed.cells(50), None);
        assert_eq!(FitAxis::Content { min: 8, max: 30 }.cells(2), Some(8));
        assert_eq!(FitAxis::Content { min: 8, max: 30 }.cells(50), Some(30));
        assert_eq!(FitAxis::Content { min: 20, max: 60 }.cells(42), Some(42));
        assert_eq!(FitAxis::Content { min: 0, max: 0 }.cells(0), Some(1));
    }
}
