//! Contract between the core and an operating-system adapter (KF-004).
//!
//! The core never calls Win32 directly. A platform crate (planned:
//! `crates/windows`) implements [`WindowProvider`]; tests and other platforms
//! can use [`MockWindowProvider`].

use serde::{Deserialize, Serialize};

use crate::geometry::{Display, Rect};

/// Opaque window identifier issued by the adapter. Only valid while the window exists.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WindowId(pub String);

impl From<&str> for WindowId {
    fn from(s: &str) -> Self {
        Self(s.to_owned())
    }
}

/// How a window is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowState {
    #[default]
    Normal,
    Maximized,
    Minimized,
}

/// A top-level window the user could arrange.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LiveWindow {
    pub id: WindowId,
    /// Stable application identifier, for example the executable name `code.exe`.
    pub app_id: String,
    pub title: String,
    /// Bounds of the window in its normal (restored) state. For minimized or
    /// maximized windows report the restored position (on Windows,
    /// `GetWindowPlacement`'s `rcNormalPosition`), not the -32000 placeholder.
    pub bounds: Rect,
    pub state: WindowState,
}

/// Why the adapter could not complete an operation.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PlatformError {
    #[error("window {0:?} no longer exists")]
    WindowGone(WindowId),
    #[error("access to window {0:?} was denied by the operating system")]
    AccessDenied(WindowId),
    #[error("platform error: {0}")]
    Other(String),
}

/// What an operating-system adapter must provide.
///
/// Implementations must:
/// - return only visible, top-level windows the current user may control;
/// - never return elevated or protected windows the process cannot legitimately touch;
/// - exclude KarasuFlow's own overlay and settings windows;
/// - report `AccessDenied` instead of trying to bypass OS restrictions.
pub trait WindowProvider {
    fn displays(&self) -> Result<Vec<Display>, PlatformError>;
    fn windows(&self) -> Result<Vec<LiveWindow>, PlatformError>;
    fn set_bounds(
        &mut self,
        id: &WindowId,
        bounds: Rect,
        state: WindowState,
    ) -> Result<(), PlatformError>;
}

/// In-memory provider for tests and for developing the UI without Windows.
#[derive(Debug, Clone, Default)]
pub struct MockWindowProvider {
    pub displays: Vec<Display>,
    pub windows: Vec<LiveWindow>,
    /// Windows that report `AccessDenied` when moved, to test error paths.
    pub denied: Vec<WindowId>,
}

impl WindowProvider for MockWindowProvider {
    fn displays(&self) -> Result<Vec<Display>, PlatformError> {
        Ok(self.displays.clone())
    }

    fn windows(&self) -> Result<Vec<LiveWindow>, PlatformError> {
        Ok(self.windows.clone())
    }

    fn set_bounds(
        &mut self,
        id: &WindowId,
        bounds: Rect,
        state: WindowState,
    ) -> Result<(), PlatformError> {
        if self.denied.contains(id) {
            return Err(PlatformError::AccessDenied(id.clone()));
        }
        let window = self
            .windows
            .iter_mut()
            .find(|w| &w.id == id)
            .ok_or_else(|| PlatformError::WindowGone(id.clone()))?;
        window.bounds = bounds;
        window.state = state;
        Ok(())
    }
}
