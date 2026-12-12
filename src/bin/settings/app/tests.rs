//! Settings state: palette selection and the theme rebuild.

use super::*;
use cookieshell::theme::{FontKind, palette, parse_color};

use crate::pages::fonts::FontToggle;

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

#[test]
fn previewing_a_text_size_rebuilds_the_theme_without_saving() {
    let mut settings = settings(palette::DEFAULT_NAME);
    let _ = settings.update(Message::FontsSizeChanged(120.0));
    assert_eq!(settings.config.appearance.fonts.size_percent, 120);
    assert!(!settings.save.dirty);
    assert!((settings.theme.fonts.scale - 1.2).abs() < 0.001);
}

#[test]
fn committing_the_text_size_marks_the_config_dirty() {
    let mut settings = settings(palette::DEFAULT_NAME);
    let _ = settings.update(Message::FontsSizeChanged(115.0));
    let _ = settings.update(Message::CommitFontSize);
    assert_eq!(settings.config.appearance.fonts.size_percent, 115);
    assert!(settings.save.dirty);
}

#[test]
fn toggling_rounded_letters_saves_the_preference() {
    let mut settings = settings(palette::DEFAULT_NAME);
    let _ = settings.update(Message::FontsToggle(FontToggle::RoundedLetters, true));
    assert!(settings.config.appearance.fonts.rounded_letters);
    assert!(settings.save.dirty);
}

#[test]
fn picking_a_family_writes_the_row_and_closes_the_picker() {
    let mut settings = settings(palette::DEFAULT_NAME);
    let _ = settings.update(Message::OpenFontPicker(FontKind::Title));
    assert_eq!(
        settings.font_picker.as_ref().map(|picker| picker.kind),
        Some(FontKind::Title)
    );
    let _ = settings.update(Message::FontPicked("Fira Sans".to_owned()));
    assert_eq!(settings.config.appearance.fonts.titles, "Fira Sans");
    assert!(settings.font_picker.is_none());
    assert!(settings.save.dirty);
}

#[test]
fn resetting_fonts_restores_the_defaults() {
    let mut settings = settings(palette::DEFAULT_NAME);
    let _ = settings.update(Message::FontsSizeChanged(140.0));
    let _ = settings.update(Message::FontsToggle(FontToggle::EmphasizedHeadings, true));
    let _ = settings.update(Message::ResetFonts);
    assert_eq!(
        settings.config.appearance.fonts,
        cookieshell::config::Fonts::default()
    );
    assert!(settings.save.dirty);
}
