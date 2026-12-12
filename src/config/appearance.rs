//! `[appearance.*]` sections: colors, fonts, shapes, components, cursors and
//! window styling. The shell applies them from [`crate::theme`].

use serde::{Deserialize, Serialize};

/// Everything under `[appearance]`.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct Appearance {
    pub colors: Colors,
    pub fonts: Fonts,
    pub shapes: Shapes,
    pub components: Components,
    pub cursors: Cursors,
    pub windows: Windows,
}

/// Named palette, or `dynamic` sampled from a wallpaper.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Colors {
    pub palette: String,
    /// Wallpaper path; only `palette = "dynamic"` reads it.
    pub wallpaper: String,
}

impl Default for Colors {
    fn default() -> Self {
        Self {
            palette: crate::theme::palette::DEFAULT_NAME.to_owned(),
            wallpaper: String::new(),
        }
    }
}

/// Font families and global text scale.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Fonts {
    /// Global text size in percent; clamped to 80..=140.
    pub size_percent: u32,
    pub emphasized_headings: bool,
    pub rounded_letters: bool,
    pub titles: String,
    pub text: String,
    pub descriptions: String,
    pub numbers: String,
    pub monospace: String,
    pub icons: String,
}

impl Default for Fonts {
    fn default() -> Self {
        Self {
            size_percent: 100,
            emphasized_headings: false,
            rounded_letters: false,
            titles: "Inter".to_owned(),
            text: "Inter".to_owned(),
            descriptions: "Inter".to_owned(),
            numbers: "Inter".to_owned(),
            monospace: "JetBrainsMono Nerd Font".to_owned(),
            icons: "JetBrainsMono Nerd Font".to_owned(),
        }
    }
}

/// Avatar, weather and artwork shape plus the corner multiplier.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Shapes {
    pub shape: String,
    /// Material 3 corner multiplier; clamped to 0.5..=2.0.
    pub corners: f32,
}

impl Default for Shapes {
    fn default() -> Self {
        Self {
            shape: "flower".to_owned(),
            corners: 1.0,
        }
    }
}

/// Sliders, switches and progress indicators.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Components {
    pub icons_in_switches: bool,
    /// Slider thickness multiplier; clamped to 0.5..=2.0.
    pub slider_thickness: f32,
    pub wavy_progress: bool,
    /// Progress bar thickness in pixels; clamped to 1..=12.
    pub progress_thickness: u32,
}

impl Default for Components {
    fn default() -> Self {
        Self {
            icons_in_switches: true,
            slider_thickness: 0.9,
            wavy_progress: true,
            progress_thickness: 4,
        }
    }
}

/// Cursor theme and size, exported to child processes.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Cursors {
    /// Cursor size in pixels; clamped to 16..=48.
    pub size: u32,
    pub theme: String,
}

impl Default for Cursors {
    fn default() -> Self {
        Self {
            size: 24,
            theme: String::new(),
        }
    }
}

/// CookieShell window borders, corners and shadows.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Windows {
    pub border: u32,
    pub corner_radius: u32,
    pub shadows: bool,
    pub shadow_thickness: u32,
    /// Shadow opacity percent; clamped to 0..=100.
    pub shadow_intensity: i32,
    pub shell_shadows: bool,
    pub shell_bar: bool,
    pub shell_panels: bool,
    pub shell_widgets: bool,
    pub shell_notifications: bool,
    pub shell_thickness: u32,
    /// Shell shadow opacity percent; clamped to 0..=100.
    pub shell_intensity: i32,
}

impl Default for Windows {
    fn default() -> Self {
        Self {
            border: 0,
            corner_radius: 16,
            shadows: true,
            shadow_thickness: 12,
            shadow_intensity: 60,
            shell_shadows: true,
            shell_bar: false,
            shell_panels: true,
            shell_widgets: true,
            shell_notifications: true,
            shell_thickness: 18,
            shell_intensity: 45,
        }
    }
}
