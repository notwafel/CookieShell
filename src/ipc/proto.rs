//! Wire types for the driftwm `state` reply and `subscribe` events.
//!
//! Positions are window/camera centers in driftwm's canvas space, which is
//! Y-up: a larger `y` is higher on screen.

use serde::Deserialize;

/// One `state` reply or `subscribe` event payload.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
pub struct StateSnapshot {
    #[serde(default)]
    pub camera: Option<[f64; 2]>,
    #[serde(default)]
    pub zoom: Option<f64>,
    #[serde(default)]
    pub windows: Vec<WindowInfo>,
    #[serde(default)]
    pub outputs: Vec<OutputInfo>,
    #[serde(default)]
    pub fullscreen: Option<ScreenWindow>,
    #[serde(default)]
    pub pinned: Vec<ScreenWindow>,
    #[serde(default)]
    pub active_bookmark: Option<String>,
    #[serde(default)]
    pub layout: Option<String>,
    #[serde(default)]
    pub layout_short: Option<String>,
}

/// A managed window.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
pub struct WindowInfo {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub app_id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub position: [f64; 2],
    #[serde(default)]
    pub size: [f64; 2],
    #[serde(default)]
    pub is_focused: bool,
    #[serde(default)]
    pub is_widget: bool,
    #[serde(default)]
    pub suspended: bool,
    #[serde(default)]
    pub mode: String,
    #[serde(default)]
    pub pid: i32,
}

/// An output (monitor) with its own camera.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
pub struct OutputInfo {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub camera: [f64; 2],
    #[serde(default)]
    pub zoom: f64,
    #[serde(default)]
    pub size: [f64; 2],
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub active_bookmark: Option<String>,
}

/// A window pinned to an output, or the fullscreen window.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
pub struct ScreenWindow {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub position: [f64; 2],
    #[serde(default)]
    pub size: [f64; 2],
    #[serde(default)]
    pub pid: i32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_defaults_are_empty() {
        let s = StateSnapshot::default();
        assert!(s.camera.is_none());
        assert!(s.zoom.is_none());
        assert!(s.windows.is_empty());
        assert!(s.outputs.is_empty());
        assert!(s.fullscreen.is_none());
        assert!(s.pinned.is_empty());
        assert!(s.active_bookmark.is_none());
        assert!(s.layout.is_none());
        assert!(s.layout_short.is_none());
    }
}
