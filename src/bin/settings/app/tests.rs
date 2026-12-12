//! Settings state: palette selection and the theme rebuild.

use super::*;
use cookieshell::theme::{palette, parse_color};

fn settings(palette_name: &str) -> Settings {
    let mut config = Config::default();
    config.appearance.colors.palette = palette_name.to_owned();
    Settings::new(config)
}

#[test]
fn selecting_a_palette_updates_the_config_and_marks_it_dirty() {
    let mut settings = settings(palette::DEFAULT_NAME);
    let _ = settings.update(Message::PaletteSelected("navy".to_owned()));
    assert_eq!(settings.config.appearance.colors.palette, "navy");
    assert!(settings.save.dirty);
}

#[test]
fn selecting_a_palette_rebuilds_the_theme() {
    let mut settings = settings(palette::DEFAULT_NAME);
    let _ = settings.update(Message::PaletteSelected("navy".to_owned()));
    assert_eq!(
        settings.theme.palette.accent,
        parse_color("#6f8cff").expect("navy accent")
    );
}

#[test]
fn editing_the_wallpaper_marks_the_config_dirty() {
    let mut settings = settings("dynamic");
    let _ = settings.update(Message::WallpaperChanged("/tmp/wall.png".to_owned()));
    assert_eq!(settings.config.appearance.colors.wallpaper, "/tmp/wall.png");
    assert!(settings.save.dirty);
}
