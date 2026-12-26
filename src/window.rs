//! Optional content-height requests for a dedicated terminal window.

use std::process::{Child, Command, Stdio};

pub struct FlexibleWindow {
    socket: String,
    window: String,
    requested: Option<u16>,
    pending: Option<Child>,
}

impl FlexibleWindow {
    /// Discover the dedicated Kitty host configured by the launcher.
    ///
    /// Existing terminal sessions and unsupported hosts have no controller.
    pub fn from_env() -> Option<Self> {
        if std::env::var("QUICKSHELF_FLEXIBLE").ok().as_deref() != Some("true") {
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
            requested: None,
            pending: None,
        })
    }

    /// Request a new terminal height in cells, bounded by the application.
    pub fn fit_rows(&mut self, content_rows: u16, min: u16, max: u16) {
        if let Some(child) = &mut self.pending {
            if matches!(child.try_wait(), Ok(None)) {
                return;
            }
            self.pending = None;
        }
        let rows = content_rows.max(min).min(max.max(min));
        if self.requested == Some(rows) {
            return;
        }
        self.requested = Some(rows);
        self.pending = Command::new("timeout")
            .args([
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
                "--height",
                &rows.to_string(),
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .ok();
    }
}

impl Drop for FlexibleWindow {
    fn drop(&mut self) {
        if let Some(mut child) = self.pending.take() {
            // A bounded helper may be in flight when the application closes.
            let _ = child.try_wait();
        }
    }
}
