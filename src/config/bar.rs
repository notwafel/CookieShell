//! `[bar]` section: bar geometry, font and palette colors.

use serde::{Deserialize, Serialize};

/// Top bar. Colors are hex strings parsed by [`crate::theme`].
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Bar {
    pub output: String,
    pub hide_on_fullscreen: bool,
    pub height: u32,
    pub margin: u32,
    pub padding: u32,
    pub radius: u32,
    pub font: String,
    pub font_size: f32,
    pub background: String,
    pub foreground: String,
    pub muted: String,
    pub accent: String,
    pub border: String,
}

impl Default for Bar {
    fn default() -> Self {
        Self {
            output: "auto".to_owned(),
            hide_on_fullscreen: true,
            height: 36,
            margin: 8,
            padding: 12,
            radius: 18,
            font: "Inter".to_owned(),
            font_size: 13.0,
            background: "#1c1c1ecc".to_owned(),
            foreground: "#f5f5f7".to_owned(),
            muted: "#a1a1a6".to_owned(),
            accent: "#8ab4ff".to_owned(),
            border: "#ffffff1a".to_owned(),
        }
    }
}
