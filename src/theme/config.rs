//! Theme construction from config: palette precedence, metrics and components.

use std::sync::atomic::{AtomicBool, Ordering};

use iced::Color;

use crate::config::{Bar, Config, Fonts as ConfigFonts};

use super::{
    DANGER, FontKind, Fonts, Metrics, Palette, TextStyle, WindowStyle, dynamic, font_for, palette,
    parse_color, shape, window_style,
};

/// Warn about an unknown palette once, not on every theme rebuild.
static UNKNOWN_PALETTE_WARNED: AtomicBool = AtomicBool::new(false);

/// Warn about an unreadable dynamic wallpaper once, not on every rebuild.
static DYNAMIC_WARNED: AtomicBool = AtomicBool::new(false);

/// Everything the UI needs from the config, pre-parsed.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub palette: Palette,
    pub text: TextStyle,
    pub metrics: Metrics,
    pub fonts: Fonts,
    /// Shape for avatars, weather and artwork.
    pub shape: shape::Shape,
    /// Corner multiplier; 1.0 is Material 3.
    pub corners: f32,
    pub slider_thickness: f32,
    pub wavy_progress: bool,
    pub progress_thickness: f32,
    /// Whether switches draw a check/cross on the knob.
    pub icons_in_switches: bool,
    pub window_style: WindowStyle,
}

impl Theme {
    /// Build a theme from config; invalid colors fall back to defaults and log
    /// one warning each. A named palette wins over the `[bar]` colors; `gray`,
    /// `dynamic` and unknown names keep them.
    pub fn from_config(config: &Config) -> Self {
        Self::from_config_with(config, None)
    }

    /// Build a theme, using `dynamic` for the colors when the config asks for
    /// it. [`resolve_dynamic`] produces the palette; `None` keeps `[bar]`.
    pub fn from_config_with(config: &Config, dynamic: Option<Palette>) -> Self {
        let dynamic = dynamic.filter(|_| is_dynamic(config));
        let defaults = Bar::default();
        // A non-finite TOML value would poison every metric derived from it.
        let font_size = if config.bar.font_size.is_finite() {
            config.bar.font_size
        } else {
            defaults.font_size
        };
        let named = named_palette(config);
        let bar_color = |value: &str, fallback: &str| color("bar", value, fallback);
        let palette = match dynamic {
            Some(dynamic) => Palette {
                danger: parse_color(DANGER).unwrap_or(Color::BLACK),
                ..dynamic
            },
            None => Palette {
                bg: match named {
                    Some(palette) => color("palette", palette.background, &defaults.background),
                    None => bar_color(&config.bar.background, &defaults.background),
                },
                fg: match named {
                    Some(palette) => color("palette", palette.foreground, &defaults.foreground),
                    None => bar_color(&config.bar.foreground, &defaults.foreground),
                },
                muted: match named {
                    Some(palette) => color("palette", palette.muted, &defaults.muted),
                    None => bar_color(&config.bar.muted, &defaults.muted),
                },
                accent: match named {
                    Some(palette) => color("palette", palette.accent, &defaults.accent),
                    None => bar_color(&config.bar.accent, &defaults.accent),
                },
                border: match named {
                    Some(palette) => color("palette", palette.border, &defaults.border),
                    None => bar_color(&config.bar.border, &defaults.border),
                },
                danger: parse_color(DANGER).unwrap_or(Color::BLACK),
            },
        };
        let appearance = &config.appearance;
        let windows = &appearance.windows;
        // Old configs only had `[bar].font`; keep it when the appearance text
        // family is still the default.
        let default_text = ConfigFonts::default().text;
        let text_family =
            if appearance.fonts.text == default_text && !config.bar.font.trim().is_empty() {
                config.bar.font.clone()
            } else {
                appearance.fonts.text.clone()
            };
        Self {
            palette,
            text: TextStyle {
                font: text_family.clone(),
                size: font_size,
            },
            metrics: Metrics {
                bar_height: config.bar.height as f32,
                bar_margin: config.bar.margin as f32,
                bar_padding: config.bar.padding as f32,
                bar_radius: config.bar.radius as f32,
                island_width_collapsed: config.island.width_collapsed as f32,
                island_width_expanded: config.island.width_expanded as f32,
                island_radius: config.island.radius as f32,
                ring_size: (font_size * 6.0).clamp(56.0, 96.0),
                ring_stroke: (font_size * 0.55).clamp(4.0, 10.0),
            },
            fonts: Fonts {
                scale: clamp(appearance.fonts.size_percent as f32, 80.0, 140.0, 100.0) / 100.0,
                emphasized_headings: appearance.fonts.emphasized_headings,
                rounded_letters: appearance.fonts.rounded_letters,
                titles: appearance.fonts.titles.clone(),
                text: text_family,
                descriptions: appearance.fonts.descriptions.clone(),
                numbers: appearance.fonts.numbers.clone(),
                monospace: appearance.fonts.monospace.clone(),
                icons: appearance.fonts.icons.clone(),
            },
            shape: shape::from_name(&appearance.shapes.shape),
            corners: shape::corner_scale(appearance.shapes.corners),
            slider_thickness: clamp(appearance.components.slider_thickness, 0.5, 2.0, 0.9),
            wavy_progress: appearance.components.wavy_progress,
            progress_thickness: appearance.components.progress_thickness.clamp(1, 12) as f32,
            icons_in_switches: appearance.components.icons_in_switches,
            window_style: window_style::resolve(windows),
        }
    }

    /// Font for `kind`; titles get semibold weight with emphasized headings.
    pub fn font(&self, kind: FontKind) -> iced::Font {
        let weight = if kind == FontKind::Title && self.fonts.emphasized_headings {
            iced::font::Weight::Semibold
        } else {
            iced::font::Weight::Normal
        };
        font_for(kind.family(&self.fonts), weight)
    }

    /// A base size scaled by `size_percent`, never below 8 px.
    pub fn text_size(&self, base: f32) -> f32 {
        (base * self.fonts.scale).max(8.0)
    }

    /// A base radius scaled by the corner multiplier, clamped to 6..=48 px.
    pub fn card_radius(&self, base: f32) -> f32 {
        (base * self.corners).clamp(6.0, 48.0)
    }

    /// Bar and pill corner radius. `[bar].radius` overrides the appearance
    /// radius only when it differs from the documented default (18), so old
    /// custom values keep working while the default follows Appearance >
    /// Windows.
    pub fn bar_radius(&self) -> f32 {
        if self.metrics.bar_radius != Bar::default().radius as f32 {
            self.metrics.bar_radius
        } else {
            self.window_style.corner_radius
        }
    }
}

/// A named palette that overrides `[bar]`; `gray`, `dynamic` and unknown names
/// keep the hand-written colors.
fn named_palette(config: &Config) -> Option<palette::Named> {
    let name = config.appearance.colors.palette.trim();
    if name.is_empty()
        || name.eq_ignore_ascii_case("dynamic")
        || name.eq_ignore_ascii_case(palette::DEFAULT_NAME)
    {
        return None;
    }
    let found = palette::get(name);
    if found.is_none() && !UNKNOWN_PALETTE_WARNED.swap(true, Ordering::Relaxed) {
        tracing::warn!(palette = name, "unknown palette; keeping [bar] colors");
    }
    found
}

/// Resolve the `dynamic` palette from the configured wallpaper.
///
/// Only `palette = "dynamic"` samples anything; an empty or unreadable path
/// yields `None` and one warning.
pub fn resolve_dynamic(config: &Config) -> Option<Palette> {
    if !is_dynamic(config) {
        return None;
    }
    let wallpaper = config.appearance.colors.wallpaper.trim();
    let home = crate::util::path::home_dir();
    let path = crate::util::path::expand_tilde(wallpaper, &home);
    let resolved = (!wallpaper.is_empty())
        .then(|| dynamic::from_path(&path))
        .flatten();
    if resolved.is_none() && !DYNAMIC_WARNED.swap(true, Ordering::Relaxed) {
        tracing::warn!(
            wallpaper,
            "dynamic palette needs a readable PNG or JPEG wallpaper; keeping the default colors"
        );
    }
    resolved
}

/// Whether the config asks for the wallpaper-derived palette.
fn is_dynamic(config: &Config) -> bool {
    config
        .appearance
        .colors
        .palette
        .trim()
        .eq_ignore_ascii_case("dynamic")
}

/// Clamp a finite value into `min..=max`; a non-finite value becomes `fallback`.
fn clamp(value: f32, min: f32, max: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        fallback
    }
}

fn color(field: &str, value: &str, fallback: &str) -> Color {
    parse_color(value).unwrap_or_else(|| {
        tracing::warn!(field, value, "invalid color; using default");
        parse_color(fallback).unwrap_or(Color::BLACK)
    })
}
