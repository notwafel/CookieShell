//! Cursor size, theme selection and the env file.

use std::path::Path;

use super::*;
use crate::message::Message;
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
fn previewing_the_size_clamps_without_saving() {
    let home = tempfile::tempdir().unwrap();
    let mut settings = settings(home.path());
    let _ = settings.update(Message::CursorSize(8.0));
    assert_eq!(settings.config.appearance.cursors.size, 16);
    assert!(!settings.save.dirty);
}

#[test]
fn committing_the_size_writes_the_env() {
    let home = tempfile::tempdir().unwrap();
    let mut settings = settings(home.path());
    let _ = settings.update(Message::CursorSize(40.0));
    let _ = settings.update(Message::CommitCursorSize);
    assert!(settings.save.dirty);
    assert!(env_text(home.path()).contains("export XCURSOR_SIZE=40"));
}

#[test]
fn committing_an_unchanged_size_does_not_write() {
    let home = tempfile::tempdir().unwrap();
    let mut settings = settings(home.path());
    let _ = settings.update(Message::CommitCursorSize);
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
fn resetting_cursors_restores_the_defaults_and_the_env() {
    let home = tempfile::tempdir().unwrap();
    let mut settings = settings(home.path());
    let _ = settings.update(Message::CursorThemeSelected("Bibata".to_owned()));
    let _ = settings.update(Message::CursorSize(40.0));
    let _ = settings.update(Message::CommitCursorSize);
    let _ = settings.update(Message::ResetCursors);
    assert_eq!(settings.config.appearance.cursors, Cursors::default());
    assert_eq!(settings.committed_cursor_size, 24);
    let text = env_text(home.path());
    assert!(text.contains("unset XCURSOR_THEME"));
    assert!(text.contains("export XCURSOR_SIZE=24"));
}
