//! `[island]` section: collapsed/expanded island sizes and visible tabs.

use serde::{Deserialize, Serialize};

/// Dynamic island geometry and tab visibility.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Island {
    pub width_collapsed: u32,
    pub width_expanded: u32,
    pub radius: u32,
    pub show_weather: bool,
    pub show_volume: bool,
    pub tabs: Vec<String>,
}

impl Default for Island {
    fn default() -> Self {
        Self {
            width_collapsed: 320,
            width_expanded: 640,
            radius: 22,
            show_weather: true,
            show_volume: true,
            tabs: ["today", "system", "about", "music"]
                .iter()
                .map(|tab| (*tab).to_owned())
                .collect(),
        }
    }
}
