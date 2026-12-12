//! Cursor size, theme selection and the env file.

use std::path::Path;

use super::*;
use crate::message::Message;
use crate::pages::appearance::AppearanceTab;
use cookieshell::config::{Config, Cursors};

fn settings(home: &Path) -> Settings {
    let mut settings = Settings::new(Config::default());
    settings.home = home.to_path_buf();
    settings
}

fn env_text(home: &Path) -> String {
    std::fs::read_to_string(home.join(".config/cookieshell/env")).unwrap()
}

#[test]
fn changing_the_size_clamps_writes_the_env_and_saves() {
    let home = tempfile::tempdir().unwrap();
    let mut settings = settings(home.path());
    let _ = settings.update(Message::CursorSize(8.0));
    assert_eq!(settings.config.appearance.cursors.size, 16);
    assert!(settings.save.dirty);
    assert!(env_text(home.path()).contains("export XCURSOR_SIZE=16"));
}

#[test]
fn setting_the_same_size_does_not_write() {
    let home = tempfile::tempdir().unwrap();
    let mut settings = settings(home.path());
    let _ = settings.update(Message::CursorSize(24.0));
    assert!(!settings.save.dirty);
    assert!(!home.path().join(".config/cookieshell/env").exists());
}

#[test]
fn selecting_a_theme_writes_the_env() {
    let home = tempfile::tempdir().unwrap();
    let mut settings = settings(home.path());
    let _ = settings.update(Message::CursorThemeSelected("Bibata".to_owned()));
    assert_eq!(settings.config.appearance.cursors.theme, "Bibata");
    assert!(settings.save.dirty);
    assert!(env_text(home.path()).contains("export XCURSOR_THEME=\"Bibata\""));
}

#[test]
fn selecting_the_system_default_unsets_the_theme() {
    let home = tempfile::tempdir().unwrap();
    let mut settings = settings(home.path());
    let _ = settings.update(Message::CursorThemeSelected("Bibata".to_owned()));
    let _ = settings.update(Message::CursorThemeSelected(String::new()));
    assert!(env_text(home.path()).contains("unset XCURSOR_THEME"));
}

#[test]
fn returning_the_size_after_a_theme_change_keeps_the_env_in_sync() {
    let home = tempfile::tempdir().unwrap();
    let mut settings = settings(home.path());
    let _ = settings.update(Message::CursorSize(40.0));
    let _ = settings.update(Message::CursorThemeSelected("Bibata".to_owned()));
    let _ = settings.update(Message::CursorSize(24.0));
    assert_eq!(settings.config.appearance.cursors.size, 24);
    let text = env_text(home.path());
    assert!(text.contains("export XCURSOR_SIZE=24"));
    assert!(text.contains("export XCURSOR_THEME=\"Bibata\""));
}

#[test]
fn cursor_themes_are_scanned_when_the_tab_opens() {
    let mut settings = Settings::new(Config::default());
    assert!(settings.cursor_themes.is_empty());
    let _ = settings.update(Message::AppearanceTab(AppearanceTab::Cursors));
    assert_eq!(
        settings.cursor_themes.first(),
        Some(&crate::cursors::CursorTheme::system_default())
    );
}

#[test]
fn an_env_failure_stays_on_the_cursors_page_and_clears_on_success() {
    let dir = tempfile::tempdir().unwrap();
    let blocked = dir.path().join("blocked");
    std::fs::write(&blocked, b"x").unwrap();
    let mut settings = Settings::new(Config::default());
    settings.home = blocked;
    let _ = settings.update(Message::CursorThemeSelected("Bibata".to_owned()));
    assert!(settings.footer.is_none(), "not a config save error");
    assert!(settings.cursors_error.is_some());

    settings.home = dir.path().to_path_buf();
    let _ = settings.update(Message::CursorThemeSelected("Adwaita".to_owned()));
    assert!(settings.cursors_error.is_none());
}

#[test]
fn resetting_cursors_restores_the_defaults_and_the_env() {
    let home = tempfile::tempdir().unwrap();
    let mut settings = settings(home.path());
    let _ = settings.update(Message::CursorThemeSelected("Bibata".to_owned()));
    let _ = settings.update(Message::CursorSize(40.0));
    let _ = settings.update(Message::ResetCursors);
    assert_eq!(settings.config.appearance.cursors, Cursors::default());
    let text = env_text(home.path());
    assert!(text.contains("unset XCURSOR_THEME"));
    assert!(text.contains("export XCURSOR_SIZE=24"));
}
