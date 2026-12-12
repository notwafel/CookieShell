//! Theme derivation tests: colors, palette precedence and appearance fields.

use super::*;
use crate::config::{Bar, Config};

fn palette_color(value: &str) -> Color {
    parse_color(value).unwrap()
}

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

#[test]
fn a_named_palette_wins_over_the_bar_colors() {
    let mut config = Config::default();
    config.bar.accent = "#ff0000".to_owned();
    config.appearance.colors.palette = "navy".to_owned();
    let theme = Theme::from_config(&config);
    assert_eq!(theme.palette.accent, palette_color("#6f8cff"));
    assert_eq!(theme.palette.bg, palette_color("#10141fdd"));
}

#[test]
fn gray_keeps_the_bar_colors() {
    let mut config = Config::default();
    config.bar.accent = "#ff0000".to_owned();
    let theme = Theme::from_config(&config);
    assert_eq!(theme.palette.accent, palette_color("#ff0000"));
}

#[test]
fn dynamic_without_a_resolvable_wallpaper_falls_back_to_gray() {
    let mut config = Config::default();
    config.bar.accent = "#ff0000".to_owned();
    config.appearance.colors.palette = "dynamic".to_owned();
    config.appearance.colors.wallpaper = "/nonexistent/wallpaper.png".to_owned();
    let theme = Theme::from_config(&config);
    assert_eq!(theme.palette.accent, palette_color("#ff0000"));
}

#[test]
fn resolve_dynamic_only_runs_for_the_dynamic_palette() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("wallpaper.png");
    let image = ::image::RgbaImage::from_pixel(4, 4, ::image::Rgba([51, 102, 255, 255]));
    image.save(&path).unwrap();

    let mut config = Config::default();
    config.appearance.colors.wallpaper = path.display().to_string();
    config.appearance.colors.palette = "navy".to_owned();
    assert!(
        resolve_dynamic(&config).is_none(),
        "a fixed palette never reads the wallpaper"
    );

    config.appearance.colors.palette = "dynamic".to_owned();
    let palette = resolve_dynamic(&config).expect("the wallpaper decodes");
    assert!(
        palette.accent.b > palette.accent.r,
        "blue wallpaper, blue accent"
    );
}

#[test]
fn from_config_with_uses_the_resolved_dynamic_palette() {
    let mut config = Config::default();
    config.bar.accent = "#ff0000".to_owned();
    config.appearance.colors.palette = "dynamic".to_owned();
    let dynamic = Palette {
        bg: palette_color("#101010"),
        fg: palette_color("#eeeeee"),
        muted: palette_color("#999999"),
        accent: palette_color("#3366ff"),
        border: palette_color("#ffffff1a"),
        danger: palette_color(DANGER),
    };
    let theme = Theme::from_config_with(&config, Some(dynamic.clone()));
    assert_eq!(theme.palette.accent, dynamic.accent);
    assert_eq!(theme.palette.bg, dynamic.bg);
}

#[test]
fn an_unknown_palette_keeps_the_bar_colors() {
    let mut config = Config::default();
    config.bar.accent = "#ff0000".to_owned();
    config.appearance.colors.palette = "no-such-palette".to_owned();
    let theme = Theme::from_config(&config);
    assert_eq!(theme.palette.accent, palette_color("#ff0000"));
}

#[test]
fn appearance_fields_reach_the_theme() {
    let mut config = Config::default();
    config.appearance.fonts.size_percent = 120;
    config.appearance.fonts.titles = "Fira Sans".to_owned();
    config.appearance.fonts.monospace = "Iosevka".to_owned();
    config.appearance.shapes.shape = "cookie 6".to_owned();
    config.appearance.shapes.corners = 1.5;
    config.appearance.components.slider_thickness = 1.4;
    config.appearance.components.wavy_progress = false;
    config.appearance.components.progress_thickness = 7;
    config.appearance.components.icons_in_switches = false;
    config.appearance.windows.border = 2;
    config.appearance.windows.corner_radius = 22;
    config.appearance.windows.shadow_intensity = 30;

    let theme = Theme::from_config(&config);
    assert_eq!(theme.fonts.scale, 1.2);
    assert_eq!(theme.fonts.titles, "Fira Sans");
    assert_eq!(theme.fonts.monospace, "Iosevka");
    assert_eq!(theme.shape, shape::Shape::Cookie6);
    assert_eq!(theme.corners, 1.5);
    assert_eq!(theme.slider_thickness, 1.4);
    assert!(!theme.wavy_progress);
    assert_eq!(theme.progress_thickness, 7.0);
    assert!(!theme.icons_in_switches);
    assert_eq!(theme.window_style.border, 2.0);
    assert_eq!(theme.window_style.corner_radius, 22.0);
    assert_eq!(theme.window_style.shadow_intensity, 30.0);
}

#[test]
fn an_unknown_shape_name_falls_back_to_the_flower() {
    let mut config = Config::default();
    config.appearance.shapes.shape = "no-such-shape".to_owned();
    assert_eq!(Theme::from_config(&config).shape, shape::Shape::Flower);
}

#[test]
fn text_size_scales_with_size_percent_and_clamps() {
    let mut config = Config::default();
    for (percent, expected) in [(80, 8.0), (100, 10.0), (140, 14.0)] {
        config.appearance.fonts.size_percent = percent;
        let theme = Theme::from_config(&config);
        assert!(
            (theme.text_size(10.0) - expected).abs() < 0.001,
            "{percent}%"
        );
    }
    config.appearance.fonts.size_percent = 80;
    assert_eq!(Theme::from_config(&config).text_size(2.0), 8.0);
}

#[test]
fn font_kinds_read_their_configured_family() {
    let mut config = Config::default();
    let fonts = &mut config.appearance.fonts;
    fonts.titles = "Title Face".to_owned();
    fonts.text = "Text Face".to_owned();
    fonts.descriptions = "Description Face".to_owned();
    fonts.numbers = "Number Face".to_owned();
    fonts.monospace = "Mono Face".to_owned();
    fonts.icons = "Icon Face".to_owned();
    let theme = Theme::from_config(&config);

    assert_eq!(FontKind::Title.family(&theme.fonts), "Title Face");
    assert_eq!(FontKind::Text.family(&theme.fonts), "Text Face");
    assert_eq!(
        FontKind::Description.family(&theme.fonts),
        "Description Face"
    );
    assert_eq!(FontKind::Number.family(&theme.fonts), "Number Face");
    assert_eq!(FontKind::Monospace.family(&theme.fonts), "Mono Face");
    assert_eq!(FontKind::Icon.family(&theme.fonts), "Icon Face");
}

#[test]
fn emphasized_headings_make_titles_semibold() {
    let mut config = Config::default();
    config.appearance.fonts.emphasized_headings = true;
    let theme = Theme::from_config(&config);

    assert_eq!(
        theme.font(FontKind::Title).weight,
        iced::font::Weight::Semibold
    );
    assert_eq!(
        theme.font(FontKind::Text).weight,
        iced::font::Weight::Normal
    );
    assert_eq!(
        theme.font(FontKind::Text).family,
        iced::font::Family::Name("Inter")
    );
}

#[test]
fn bar_radius_follows_appearance_unless_overridden() {
    let mut config = Config::default();
    config.appearance.windows.corner_radius = 24;
    assert_eq!(Theme::from_config(&config).bar_radius(), 24.0);

    config.bar.radius = 18;
    assert_eq!(
        Theme::from_config(&config).bar_radius(),
        24.0,
        "the documented default follows Appearance > Windows"
    );

    config.bar.radius = 12;
    assert_eq!(
        Theme::from_config(&config).bar_radius(),
        12.0,
        "an old custom value still wins"
    );
}

#[test]
fn window_style_values_are_clamped() {
    let mut config = Config::default();
    config.appearance.windows.border = 99;
    config.appearance.windows.corner_radius = 99;
    config.appearance.windows.shadow_thickness = 99;
    config.appearance.windows.shell_thickness = 99;
    config.appearance.windows.shadow_intensity = 400;
    config.appearance.windows.shell_intensity = -5;
    config.appearance.shapes.corners = f32::NAN;

    let theme = Theme::from_config(&config);
    assert_eq!(theme.window_style.border, 8.0);
    assert_eq!(theme.window_style.corner_radius, 32.0);
    assert_eq!(theme.window_style.shadow_thickness, 32.0);
    assert_eq!(theme.window_style.shell_thickness, 32.0);
    assert_eq!(theme.window_style.shadow_intensity, 100.0);
    assert_eq!(theme.window_style.shell_intensity, 0.0);
    assert_eq!(theme.corners, 1.0);
}

#[test]
fn card_radius_scales_with_corners_and_clamps() {
    let mut config = Config::default();
    config.appearance.shapes.corners = 1.0;
    let theme = Theme::from_config(&config);
    assert_eq!(theme.card_radius(18.0), 18.0);
    assert_eq!(theme.card_radius(4.0), 6.0);

    config.appearance.shapes.corners = 0.5;
    let theme = Theme::from_config(&config);
    assert_eq!(theme.card_radius(18.0), 9.0);

    config.appearance.shapes.corners = 2.0;
    let theme = Theme::from_config(&config);
    assert_eq!(theme.card_radius(18.0), 36.0);
    assert_eq!(theme.card_radius(40.0), 48.0);
}

#[test]
fn appearance_values_are_clamped_in_the_theme_too() {
    let mut config = Config::default();
    config.appearance.fonts.size_percent = 500;
    config.appearance.shapes.corners = 0.1;
    config.appearance.components.slider_thickness = 9.0;
    config.appearance.components.progress_thickness = 0;
    config.appearance.windows.shadow_intensity = -40;

    let theme = Theme::from_config(&config);
    assert_eq!(theme.fonts.scale, 1.4);
    assert_eq!(theme.corners, 0.5);
    assert_eq!(theme.slider_thickness, 2.0);
    assert_eq!(theme.progress_thickness, 1.0);
    assert_eq!(theme.window_style.shadow_intensity, 0.0);
}
