//! Settings state: palette selection, the dynamic cache and the theme rebuild.

use super::*;
use cookieshell::fonts::Fallback;
use cookieshell::theme::{FontKind, palette, parse_color};

use crate::pages::fonts::FontToggle;

fn settings(palette_name: &str) -> Settings {
    let mut config = Config::default();
    config.appearance.colors.palette = palette_name.to_owned();
    Settings::new(config)
}

/// A 4×4 opaque blue PNG and its path.
fn wallpaper(dir: &tempfile::TempDir) -> String {
    let path = dir.path().join("wall.png");
    ::image::RgbaImage::from_pixel(4, 4, ::image::Rgba([51, 102, 255, 255]))
        .save(&path)
        .expect("write wallpaper");
    path.display().to_string()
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
fn re_selecting_the_same_palette_is_a_single_edit() {
    let mut settings = settings(palette::DEFAULT_NAME);
    let _ = settings.update(Message::PaletteSelected("navy".to_owned()));
    let edited = settings.save.last_edit;
    let _ = settings.update(Message::PaletteSelected("NAVY".to_owned()));
    assert_eq!(settings.save.last_edit, edited, "second press is a no-op");
    assert_eq!(settings.config.appearance.colors.palette, "navy");
    assert!(settings.save.dirty);
}

#[test]
fn switching_tabs_does_not_mark_the_config_dirty() {
    let mut settings = settings(palette::DEFAULT_NAME);
    let _ = settings.update(Message::AppearanceTab(AppearanceTab::Fonts));
    assert_eq!(settings.appearance_tab, AppearanceTab::Fonts);
    assert!(!settings.save.dirty);
}

#[test]
fn editing_the_wallpaper_marks_the_config_dirty() {
    let mut settings = settings("dynamic");
    let _ = settings.update(Message::WallpaperChanged("/tmp/wall.png".to_owned()));
    assert_eq!(settings.config.appearance.colors.wallpaper, "/tmp/wall.png");
    assert!(settings.save.dirty);
}

#[test]
fn typing_the_wallpaper_waits_for_the_commit() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = wallpaper(&dir);
    let mut settings = settings("dynamic");
    let _ = settings.update(Message::WallpaperChanged(path.clone()));
    assert!(
        settings.dynamic.is_none(),
        "typing does not decode the file"
    );
    assert!(settings.dynamic_path.is_empty());

    let _ = settings.update(Message::CommitWallpaper);
    assert!(settings.dynamic.is_some(), "commit samples the wallpaper");
    assert_eq!(settings.dynamic_path, path);
}

#[test]
fn selecting_dynamic_uses_the_sampled_wallpaper() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut config = Config::default();
    config.appearance.colors.wallpaper = wallpaper(&dir);
    let mut settings = Settings::new(config);
    assert!(
        settings.dynamic.is_some(),
        "startup samples the wallpaper for the preview"
    );

    let _ = settings.update(Message::PaletteSelected("dynamic".to_owned()));
    assert!(settings.theme.palette.accent.b > settings.theme.palette.accent.r);
    assert!(settings.save.dirty);
}

#[test]
fn an_unreadable_wallpaper_reports_an_error() {
    let mut config = Config::default();
    config.appearance.colors.wallpaper = "/nonexistent/wall.png".to_owned();
    let settings = Settings::new(config);
    assert!(settings.dynamic.is_none());
    assert!(settings.dynamic_error.is_some());
}

#[test]
fn changing_the_text_size_rebuilds_the_theme_and_saves() {
    let mut settings = settings(palette::DEFAULT_NAME);
    let _ = settings.update(Message::FontsSizeChanged(120.0));
    assert_eq!(settings.config.appearance.fonts.size_percent, 120);
    assert!(settings.save.dirty);
    assert!((settings.theme.fonts.scale - 1.2).abs() < 0.001);
}

#[test]
fn setting_the_same_text_size_does_not_mark_dirty() {
    let mut settings = settings(palette::DEFAULT_NAME);
    let _ = settings.update(Message::FontsSizeChanged(100.0));
    assert!(!settings.save.dirty);
}

#[test]
fn opening_the_picker_marks_the_load_in_flight() {
    let mut settings = settings(palette::DEFAULT_NAME);
    let _ = settings.update(Message::OpenFontPicker(FontKind::Text));
    assert!(settings.fonts.loading);
    let _ = settings.update(Message::FontsLoaded);
    assert!(!settings.fonts.loading);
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
fn picking_the_current_family_closes_without_a_save() {
    let mut settings = settings(palette::DEFAULT_NAME);
    let _ = settings.update(Message::OpenFontPicker(FontKind::Title));
    let _ = settings.update(Message::FontPicked("Inter".to_owned()));
    assert!(settings.font_picker.is_none());
    assert!(!settings.save.dirty);
}

#[test]
fn resetting_unchanged_fonts_does_not_mark_dirty() {
    let mut settings = settings(palette::DEFAULT_NAME);
    let _ = settings.update(Message::ResetFonts);
    assert!(!settings.save.dirty);
}

#[test]
fn fallback_notes_wait_for_the_load() {
    let missing = FontsState {
        families: vec!["Inter".to_owned()],
        fallback: Fallback::Missing,
        loaded: false,
        loading: false,
    };
    assert_eq!(missing.fallback_note(), None, "not loaded yet");

    let loaded = FontsState {
        loaded: true,
        ..missing.clone()
    };
    assert_eq!(
        loaded.fallback_note(),
        Some("fc-list unavailable; showing defaults")
    );
    let empty = FontsState {
        fallback: Fallback::Empty,
        ..loaded.clone()
    };
    assert_eq!(
        empty.fallback_note(),
        Some("fc-list found no fonts; showing defaults")
    );
    let real = FontsState {
        fallback: Fallback::None,
        ..empty
    };
    assert_eq!(real.fallback_note(), None);
}

#[test]
fn rounded_note_waits_for_the_load_and_a_rounded_face() {
    let base = FontsState {
        families: vec!["Arial".to_owned()],
        fallback: Fallback::None,
        loaded: false,
        loading: false,
    };
    assert_eq!(base.rounded_note(true), None, "not loaded yet");

    let loaded = FontsState {
        loaded: true,
        ..base
    };
    assert_eq!(
        loaded.rounded_note(true),
        Some("No rounded family installed")
    );
    assert_eq!(loaded.rounded_note(false), None, "switch off");

    let rounded = FontsState {
        families: vec!["Quicksand".to_owned()],
        ..loaded
    };
    assert_eq!(rounded.rounded_note(true), None);
}

#[test]
fn resetting_fonts_clears_the_legacy_bar_font() {
    let mut config = Config::default();
    config.bar.font = "Fira Sans".to_owned();
    let mut settings = Settings::new(config);
    assert_eq!(settings.theme.fonts.text, "Fira Sans");

    let _ = settings.update(Message::ResetFonts);
    assert!(settings.config.bar.font.is_empty());
    assert_eq!(settings.theme.fonts.text, "Inter");
    assert!(settings.save.dirty);
}

#[test]
fn picking_a_text_family_clears_the_legacy_bar_font() {
    let mut config = Config::default();
    config.bar.font = "Fira Sans".to_owned();
    let mut settings = Settings::new(config);

    let _ = settings.update(Message::OpenFontPicker(FontKind::Text));
    let _ = settings.update(Message::FontPicked("Inter".to_owned()));
    assert!(settings.config.bar.font.is_empty());
    assert_eq!(settings.config.appearance.fonts.text, "Inter");
    assert_eq!(settings.theme.fonts.text, "Inter");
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
