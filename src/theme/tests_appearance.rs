//! Every `[appearance]` key reaches the theme.

use super::*;
use crate::config::{Config, Fonts as ConfigFonts};

#[test]
fn bar_font_is_kept_until_the_appearance_text_family_is_set() {
    let mut config = Config::default();
    config.bar.font = "Bar Face".to_owned();
    assert_eq!(Theme::from_config(&config).fonts.text, "Bar Face");

    config.appearance.fonts.text = "Text Face".to_owned();
    let theme = Theme::from_config(&config);
    assert_eq!(theme.fonts.text, "Text Face");
    assert_eq!(
        theme.font(FontKind::Text).family,
        iced::font::Family::Name("Text Face")
    );

    config.appearance.fonts.text = ConfigFonts::default().text;
    config.bar.font.clear();
    assert_eq!(Theme::from_config(&config).fonts.text, "Inter");
}

#[test]
fn every_appearance_key_reaches_the_theme() {
    let mut config = Config::default();
    let fonts = &mut config.appearance.fonts;
    fonts.size_percent = 125;
    fonts.emphasized_headings = true;
    fonts.rounded_letters = true;
    fonts.titles = "Title Face".to_owned();
    fonts.text = "Text Face".to_owned();
    fonts.descriptions = "Description Face".to_owned();
    fonts.numbers = "Number Face".to_owned();
    fonts.monospace = "Mono Face".to_owned();
    fonts.icons = "Icon Face".to_owned();
    config.appearance.shapes.shape = "cookie 9".to_owned();
    config.appearance.shapes.corners = 1.25;
    config.appearance.components.slider_thickness = 1.5;
    config.appearance.components.wavy_progress = false;
    config.appearance.components.progress_thickness = 9;
    config.appearance.components.icons_in_switches = false;
    let windows = &mut config.appearance.windows;
    windows.border = 3;
    windows.corner_radius = 21;
    windows.shadows = false;
    windows.shadow_thickness = 20;
    windows.shadow_intensity = 40;
    windows.shell_shadows = true;
    windows.shell_bar = true;
    windows.shell_panels = false;
    windows.shell_widgets = false;
    windows.shell_notifications = false;
    windows.shell_thickness = 14;
    windows.shell_intensity = 33;

    let theme = Theme::from_config(&config);
    assert_eq!(theme.fonts.scale, 1.25);
    assert!(theme.fonts.emphasized_headings);
    assert!(theme.fonts.rounded_letters);
    assert_eq!(theme.fonts.titles, "Title Face");
    assert_eq!(theme.fonts.text, "Text Face");
    assert_eq!(theme.fonts.descriptions, "Description Face");
    assert_eq!(theme.fonts.numbers, "Number Face");
    assert_eq!(theme.fonts.monospace, "Mono Face");
    assert_eq!(theme.fonts.icons, "Icon Face");
    assert_eq!(
        theme.font(FontKind::Title).weight,
        iced::font::Weight::Semibold
    );
    assert_eq!(
        theme.font(FontKind::Text).family,
        iced::font::Family::Name("Text Face")
    );
    assert_eq!(theme.shape, shape::Shape::Cookie9);
    assert_eq!(theme.corners, 1.25);
    assert_eq!(theme.slider_thickness, 1.5);
    assert!(!theme.wavy_progress);
    assert_eq!(theme.progress_thickness, 9.0);
    assert!(!theme.icons_in_switches);

    let style = &theme.window_style;
    assert_eq!(style.border, 3.0);
    assert_eq!(style.corner_radius, 21.0);
    assert!(!style.shadows);
    assert_eq!(style.shadow_thickness, 20.0);
    assert_eq!(style.shadow_intensity, 40.0);
    assert!(style.shell_shadows);
    assert!(style.shell_bar);
    assert!(!style.shell_panels);
    assert!(!style.shell_widgets);
    assert!(!style.shell_notifications);
    assert_eq!(style.shell_thickness, 14.0);
    assert_eq!(style.shell_intensity, 33.0);
}
