//! Components switch and slider state.

use super::*;
use cookieshell::config::{Components, Config};

fn settings() -> Settings {
    Settings::new(Config::default())
}

#[test]
fn toggling_icons_updates_the_config_and_theme() {
    let mut settings = settings();
    let _ = settings.update(Message::ComponentsToggle(ComponentToggle::IconsInSwitches));
    assert!(!settings.config.appearance.components.icons_in_switches);
    assert!(!settings.theme.icons_in_switches);
    assert!(settings.save.dirty);
}

#[test]
fn previewing_the_slider_thickness_rebuilds_the_theme_without_saving() {
    let mut settings = settings();
    let _ = settings.update(Message::SliderThickness(1.4));
    assert_eq!(settings.config.appearance.components.slider_thickness, 1.4);
    assert_eq!(settings.theme.slider_thickness, 1.4);
    assert!(!settings.save.dirty);
}

#[test]
fn committing_the_slider_thickness_marks_the_config_dirty() {
    let mut settings = settings();
    let _ = settings.update(Message::SliderThickness(1.4));
    let _ = settings.update(Message::CommitSliderThickness);
    assert!(settings.save.dirty);
}

#[test]
fn committing_an_unchanged_thickness_does_not_mark_dirty() {
    let mut settings = settings();
    let _ = settings.update(Message::CommitSliderThickness);
    assert!(!settings.save.dirty);
}

#[test]
fn wavy_progress_toggles_and_saves() {
    let mut settings = settings();
    let _ = settings.update(Message::WavyProgress(false));
    assert!(!settings.config.appearance.components.wavy_progress);
    assert!(!settings.theme.wavy_progress);
    assert!(settings.save.dirty);
}

#[test]
fn progress_thickness_previews_then_commits() {
    let mut settings = settings();
    let _ = settings.update(Message::ProgressThickness(9.0));
    assert_eq!(settings.config.appearance.components.progress_thickness, 9);
    assert_eq!(settings.theme.progress_thickness, 9.0);
    assert!(!settings.save.dirty);
    let _ = settings.update(Message::CommitProgressThickness);
    assert!(settings.save.dirty);
}

#[test]
fn resetting_components_restores_the_defaults() {
    let mut settings = settings();
    let _ = settings.update(Message::ComponentsToggle(ComponentToggle::IconsInSwitches));
    let _ = settings.update(Message::SliderThickness(1.8));
    let _ = settings.update(Message::ProgressThickness(10.0));
    let _ = settings.update(Message::ResetComponents);
    assert_eq!(settings.config.appearance.components, Components::default());
    assert_eq!(settings.committed_slider_thickness, 0.9);
    assert_eq!(settings.committed_progress_thickness, 4);
    assert!(settings.save.dirty);
}

#[test]
fn resetting_unchanged_components_does_not_mark_dirty() {
    let mut settings = settings();
    let _ = settings.update(Message::ResetComponents);
    assert!(!settings.save.dirty);
}

#[test]
fn opening_shapes_switches_the_appearance_tab() {
    let mut settings = settings();
    let _ = settings.update(Message::OpenShapes);
    assert_eq!(settings.appearance_tab, AppearanceTab::Shapes);
}
