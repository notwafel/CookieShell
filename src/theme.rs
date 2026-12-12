//! Theme derived from config: parsed colors plus text and layout metrics.
use iced::Color;

mod color;
mod config;
pub mod dynamic;
mod font;
pub mod palette;
pub mod shape;
pub use color::parse_color;
pub use config::{Theme, resolve_dynamic};
pub use font::{FontKind, font_for};

/// Accent used when a wallpaper has no usable hue; also the gray default.
pub const DEFAULT_ACCENT: &str = "#8ab4ff";

/// Destructive actions (Reboot, Shutdown, tray Quit); not configurable yet.
pub const DANGER: &str = "#ff6b6b";

/// Colors parsed from the active palette or `[bar]`, with defaults for invalid
/// values.
#[derive(Debug, Clone, PartialEq)]
pub struct Palette {
    pub bg: Color,
    pub fg: Color,
    pub muted: Color,
    pub accent: Color,
    pub border: Color,
    pub danger: Color,
}

/// Font family name and base size.
#[derive(Debug, Clone, PartialEq)]
pub struct TextStyle {
    pub font: String,
    pub size: f32,
}

/// Font settings from `[appearance.fonts]`; applied by the shell in S9.
#[derive(Debug, Clone, PartialEq)]
pub struct Fonts {
    /// Global text scale; `size_percent / 100`, clamped to 0.8..=1.4.
    pub scale: f32,
    pub emphasized_headings: bool,
    pub rounded_letters: bool,
    pub titles: String,
    pub text: String,
    pub descriptions: String,
    pub numbers: String,
    pub monospace: String,
    pub icons: String,
}

/// Window styling from `[appearance.windows]`.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowStyle {
    pub border: f32,
    pub corner_radius: f32,
    pub shadows: bool,
    pub shadow_thickness: f32,
    pub shadow_intensity: f32,
    pub shell_shadows: bool,
    pub shell_bar: bool,
    pub shell_panels: bool,
    pub shell_widgets: bool,
    pub shell_notifications: bool,
    pub shell_thickness: f32,
    pub shell_intensity: f32,
}

/// Layout values in logical pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct Metrics {
    pub bar_height: f32,
    pub bar_margin: f32,
    pub bar_padding: f32,
    pub bar_radius: f32,
    pub island_width_collapsed: f32,
    pub island_width_expanded: f32,
    pub island_radius: f32,
    /// Canvas diameter of a System tab ring.
    pub ring_size: f32,
    /// Stroke width of a System tab ring.
    pub ring_stroke: f32,
}

#[cfg(test)]
mod tests;
