//! Theme derived from config: parsed colors plus text and layout metrics.

use iced::Color;

use crate::config::{Bar, Config};

pub mod palette;

/// Parse `#rgb`, `#rrggbb` or `#rrggbbaa`; anything else is `None`.
pub fn parse_color(value: &str) -> Option<Color> {
    let bytes = value.strip_prefix('#')?.as_bytes();
    let (r, g, b, a) = match bytes.len() {
        3 => (
            nibble(*bytes.first()?)? * 17,
            nibble(*bytes.get(1)?)? * 17,
            nibble(*bytes.get(2)?)? * 17,
            255,
        ),
        6 => (
            byte_at(bytes, 0)?,
            byte_at(bytes, 2)?,
            byte_at(bytes, 4)?,
            255,
        ),
        8 => (
            byte_at(bytes, 0)?,
            byte_at(bytes, 2)?,
            byte_at(bytes, 4)?,
            byte_at(bytes, 6)?,
        ),
        _ => return None,
    };
    Some(Color {
        r: f32::from(r) / 255.0,
        g: f32::from(g) / 255.0,
        b: f32::from(b) / 255.0,
        a: f32::from(a) / 255.0,
    })
}

fn nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn byte_at(bytes: &[u8], index: usize) -> Option<u8> {
    Some(nibble(*bytes.get(index)?)? * 16 + nibble(*bytes.get(index + 1)?)?)
}

/// Destructive actions (Reboot, Shutdown, tray Quit); not configurable yet.
const DANGER: &str = "#ff6b6b";

/// Colors parsed from `[bar]`, with defaults for invalid values.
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

/// Everything the UI needs from the config, pre-parsed.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub palette: Palette,
    pub text: TextStyle,
    pub metrics: Metrics,
}

impl Theme {
    /// Build a theme from config; invalid colors fall back to defaults and log
    /// one warning each.
    pub fn from_config(config: &Config) -> Self {
        let defaults = Bar::default();
        // A non-finite TOML value would poison every metric derived from it.
        let font_size = if config.bar.font_size.is_finite() {
            config.bar.font_size
        } else {
            defaults.font_size
        };
        Self {
            palette: Palette {
                bg: color(
                    "bar.background",
                    &config.bar.background,
                    &defaults.background,
                ),
                fg: color(
                    "bar.foreground",
                    &config.bar.foreground,
                    &defaults.foreground,
                ),
                muted: color("bar.muted", &config.bar.muted, &defaults.muted),
                accent: color("bar.accent", &config.bar.accent, &defaults.accent),
                border: color("bar.border", &config.bar.border, &defaults.border),
                danger: parse_color(DANGER).unwrap_or(Color::BLACK),
            },
            text: TextStyle {
                font: config.bar.font.clone(),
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
        }
    }
}

fn color(name: &str, value: &str, fallback: &str) -> Color {
    parse_color(value).unwrap_or_else(|| {
        tracing::warn!(field = name, value, "invalid color; using default");
        parse_color(fallback).unwrap_or(Color::BLACK)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_six_and_eight_digit_hex() {
        let c = parse_color("#1c1c1ecc").unwrap();
        assert!((c.a - 0.8).abs() < 0.01);
        assert_eq!(parse_color("#ffffff").unwrap().a, 1.0);
        assert!(parse_color("red").is_none());
    }

    #[test]
    fn parses_short_hex() {
        assert_eq!(parse_color("#fff"), parse_color("#ffffff"));
    }

    #[test]
    fn invalid_color_falls_back_to_default() {
        let mut config = Config::default();
        config.bar.background = "not-a-color".to_owned();
        let theme = Theme::from_config(&config);
        assert_eq!(theme.palette.bg, parse_color("#1c1c1ecc").unwrap());
    }

    #[test]
    fn ring_metrics_scale_with_the_font_and_clamp() {
        let mut config = Config::default();
        let theme = Theme::from_config(&config);
        assert!((theme.metrics.ring_size - 78.0).abs() < 0.01);
        assert!((theme.metrics.ring_stroke - 7.15).abs() < 0.01);
        config.bar.font_size = 100.0;
        let theme = Theme::from_config(&config);
        assert_eq!(theme.metrics.ring_size, 96.0);
        assert_eq!(theme.metrics.ring_stroke, 10.0);
    }

    #[test]
    fn non_finite_font_size_falls_back_to_the_default() {
        let default = Bar::default().font_size;
        for font_size in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let mut config = Config::default();
            config.bar.font_size = font_size;
            let theme = Theme::from_config(&config);
            assert_eq!(theme.text.size, default);
            assert!((theme.metrics.ring_size - 78.0).abs() < 0.01);
            assert!((theme.metrics.ring_stroke - 7.15).abs() < 0.01);
        }
    }
}
