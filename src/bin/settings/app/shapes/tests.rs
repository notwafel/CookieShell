//! Shape selection and corner preview state.

use super::*;
use cookieshell::config::{Config, Shapes};
use cookieshell::theme::shape::Shape;

fn settings() -> Settings {
    Settings::new(Config::default())
}

#[test]
fn selecting_a_shape_updates_the_config_and_theme() {
    let mut settings = settings();
    let _ = settings.update(Message::ShapeSelected("cookie 6".to_owned()));
    assert_eq!(settings.config.appearance.shapes.shape, "cookie 6");
    assert_eq!(settings.theme.shape, Shape::Cookie6);
    assert!(settings.save.dirty);
}

#[test]
fn selecting_the_current_shape_does_not_mark_dirty() {
    let mut settings = settings();
    let _ = settings.update(Message::ShapeSelected("flower".to_owned()));
    assert!(!settings.save.dirty);
}

#[test]
fn changing_corners_marks_the_config_dirty_without_a_release() {
    let mut settings = settings();
    let _ = settings.update(Message::CornersChanged(1.5));
    assert_eq!(settings.config.appearance.shapes.corners, 1.5);
    assert_eq!(settings.theme.corners, 1.5);
    assert!(settings.save.dirty);
}

#[test]
fn corner_changes_are_clamped() {
    let mut settings = settings();
    let _ = settings.update(Message::CornersChanged(9.0));
    assert_eq!(settings.config.appearance.shapes.corners, 2.0);
    assert!(settings.save.dirty);
}

#[test]
fn resetting_shapes_restores_the_defaults() {
    let mut settings = settings();
    let _ = settings.update(Message::ShapeSelected("heart".to_owned()));
    let _ = settings.update(Message::CornersChanged(1.8));
    let _ = settings.update(Message::ResetShapes);
    assert_eq!(settings.config.appearance.shapes, Shapes::default());
    assert!(settings.save.dirty);
}

#[test]
fn resetting_unchanged_shapes_does_not_mark_dirty() {
    let mut settings = settings();
    let _ = settings.update(Message::ResetShapes);
    assert!(!settings.save.dirty);
}
