//! `[desktops]` section: canvas coordinates and display mode.

use serde::{Deserialize, Serialize};

/// Desktops shown in the bar's left zone.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Desktops {
    pub mode: String,
    pub active_radius: f64,
    pub snap_back: bool,
    pub idle_ms: u64,
    pub show: String,
    pub max_title_chars: usize,
    pub items: Vec<DesktopItem>,
}

impl Default for Desktops {
    fn default() -> Self {
        Self {
            mode: "canvas".to_owned(),
            active_radius: 900.0,
            snap_back: false,
            idle_ms: 800,
            show: "dots".to_owned(),
            max_title_chars: 40,
            items: Vec::new(),
        }
    }
}

/// One named camera position on the canvas.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct DesktopItem {
    pub name: String,
    pub label: String,
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

impl Default for DesktopItem {
    fn default() -> Self {
        Self {
            name: String::new(),
            label: String::new(),
            x: 0.0,
            y: 0.0,
            zoom: 1.0,
        }
    }
}
