//! Windows page edits: borders, corners and both shadow sets.

use super::*;
use crate::message::Message;
use cookieshell::config::{Config, Windows};

fn settings() -> Settings {
    Settings::new(Config::default())
}

#[test]
fn border_changes_are_clamped_saved_and_reach_the_theme() {
    let mut settings = settings();
    let _ = settings.update(Message::WindowBorder(3.0));
    assert_eq!(settings.config.appearance.windows.border, 3);
    assert_eq!(settings.theme.window_style.border, 3.0);
    assert!(settings.save.dirty);

    let _ = settings.update(Message::WindowBorder(99.0));
    assert_eq!(settings.config.appearance.windows.border, 8);
}

#[test]
fn corner_radius_changes_are_clamped_and_saved() {
    let mut settings = settings();
    let _ = settings.update(Message::WindowCornerRadius(22.0));
    assert_eq!(settings.config.appearance.windows.corner_radius, 22);
    assert_eq!(settings.theme.window_style.corner_radius, 22.0);
    assert!(settings.save.dirty);

    let _ = settings.update(Message::WindowCornerRadius(99.0));
    assert_eq!(settings.config.appearance.windows.corner_radius, 32);
}

#[test]
fn window_shadow_switch_saves_and_reaches_the_theme() {
    let mut settings = settings();
    let _ = settings.update(Message::WindowShadows(false));
    assert!(!settings.config.appearance.windows.shadows);
    assert!(!settings.theme.window_style.shadows);
    assert!(settings.save.dirty);
}

#[test]
fn shadow_thickness_and_intensity_are_clamped() {
    let mut settings = settings();
    let _ = settings.update(Message::WindowShadowThickness(99.0));
    assert_eq!(settings.config.appearance.windows.shadow_thickness, 32);
    let _ = settings.update(Message::WindowShadowIntensity(-10.0));
    assert_eq!(settings.config.appearance.windows.shadow_intensity, 0);
    assert_eq!(settings.theme.window_style.shadow_thickness, 32.0);
    assert_eq!(settings.theme.window_style.shadow_intensity, 0.0);
    assert!(settings.save.dirty);
}

#[test]
fn shell_master_switch_and_sub_toggles_write_their_fields() {
    let mut settings = settings();
    let _ = settings.update(Message::ShellShadows(false));
    assert!(!settings.config.appearance.windows.shell_shadows);

    let _ = settings.update(Message::ShellBar(true));
    assert!(settings.config.appearance.windows.shell_bar);
    let _ = settings.update(Message::ShellPanels(false));
    assert!(!settings.config.appearance.windows.shell_panels);
    let _ = settings.update(Message::ShellWidgets(false));
    assert!(!settings.config.appearance.windows.shell_widgets);
    let _ = settings.update(Message::ShellNotifications(false));
    assert!(!settings.config.appearance.windows.shell_notifications);
    assert!(settings.save.dirty);
}

#[test]
fn shell_thickness_and_intensity_are_clamped() {
    let mut settings = settings();
    let _ = settings.update(Message::ShellThickness(40.0));
    assert_eq!(settings.config.appearance.windows.shell_thickness, 32);
    let _ = settings.update(Message::ShellIntensity(400.0));
    assert_eq!(settings.config.appearance.windows.shell_intensity, 100);
    assert_eq!(settings.theme.window_style.shell_thickness, 32.0);
    assert_eq!(settings.theme.window_style.shell_intensity, 100.0);
    assert!(settings.save.dirty);
}

#[test]
fn setting_the_same_values_does_not_mark_dirty() {
    let mut settings = settings();
    for message in [
        Message::WindowBorder(0.0),
        Message::WindowCornerRadius(16.0),
        Message::WindowShadowThickness(12.0),
        Message::WindowShadowIntensity(60.0),
        Message::ShellThickness(18.0),
        Message::ShellIntensity(45.0),
    ] {
        let _ = settings.update(message);
    }
    assert!(!settings.save.dirty);
}

#[test]
fn master_switch_off_and_on_keeps_stored_sub_toggles() {
    let mut settings = settings();
    let _ = settings.update(Message::ShellBar(true));
    assert!(settings.theme.window_style.shell_bar);

    let _ = settings.update(Message::ShellShadows(false));
    assert!(
        settings.config.appearance.windows.shell_bar,
        "the UI keeps the stored choice"
    );
    assert!(
        !settings.theme.window_style.shell_bar,
        "the shell sees the gated value"
    );

    let _ = settings.update(Message::ShellShadows(true));
    assert!(settings.config.appearance.windows.shell_bar);
    assert!(settings.theme.window_style.shell_bar);
}

#[test]
fn reset_windows_restores_the_defaults() {
    let mut settings = settings();
    let _ = settings.update(Message::WindowBorder(4.0));
    let _ = settings.update(Message::ShellBar(true));
    let _ = settings.update(Message::ResetWindows);
    assert_eq!(settings.config.appearance.windows, Windows::default());
    assert!(settings.save.dirty);
}

#[test]
fn resetting_unchanged_windows_does_not_mark_dirty() {
    let mut settings = settings();
    let _ = settings.update(Message::ResetWindows);
    assert!(!settings.save.dirty);
}
