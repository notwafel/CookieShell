//! Infinity Desktop state: mode, snap-back, list edits and validation.

use cookieshell::config::{Config, DesktopItem};

use super::*;
use crate::desktops::Field;
use crate::message::Message;

fn item(name: &str) -> DesktopItem {
    DesktopItem {
        name: name.to_owned(),
        label: name.to_owned(),
        x: 0.0,
        y: 0.0,
        zoom: 1.0,
    }
}

fn settings(items: Vec<DesktopItem>) -> Settings {
    let mut config = Config::default();
    config.desktops.items = items;
    Settings::new(config)
}

#[test]
fn a_mode_switch_writes_the_value_and_marks_dirty() {
    let mut settings = settings(vec![item("main")]);
    let _ = settings.update(Message::InfinityMode("fixed".to_owned()));
    assert_eq!(settings.config.desktops.mode, "fixed");
    assert!(settings.save.dirty);

    let _ = settings.update(Message::InfinityMode("canvas".to_owned()));
    assert_eq!(settings.config.desktops.mode, "canvas");
}

#[test]
fn an_unknown_mode_falls_back_to_canvas() {
    let mut settings = settings(vec![item("main")]);
    let _ = settings.update(Message::InfinityMode("wat".to_owned()));
    assert_eq!(settings.config.desktops.mode, "canvas");
    assert!(!settings.save.dirty, "canvas is already the default");
}

#[test]
fn snap_and_the_two_sliders_write_their_values() {
    let mut settings = settings(vec![item("main")]);
    let _ = settings.update(Message::InfinitySnap(true));
    assert!(settings.config.desktops.snap_back);

    let _ = settings.update(Message::InfinityIdle(1234.0));
    assert_eq!(settings.config.desktops.idle_ms, 1234);

    let _ = settings.update(Message::InfinityRadius(1500.0));
    assert_eq!(settings.config.desktops.active_radius, 1500.0);
    assert!(settings.save.dirty);
}

#[test]
fn the_sliders_clamp_to_their_ranges() {
    let mut settings = settings(vec![item("main")]);
    let _ = settings.update(Message::InfinityIdle(10.0));
    assert_eq!(settings.config.desktops.idle_ms, 200);
    let _ = settings.update(Message::InfinityIdle(9000.0));
    assert_eq!(settings.config.desktops.idle_ms, 3000);

    let _ = settings.update(Message::InfinityRadius(10.0));
    assert_eq!(settings.config.desktops.active_radius, 200.0);
    let _ = settings.update(Message::InfinityRadius(9000.0));
    assert_eq!(settings.config.desktops.active_radius, 2000.0);
}

#[test]
fn adding_a_desktop_writes_a_valid_list() {
    let mut settings = settings(vec![item("main")]);
    let _ = settings.update(Message::DesktopAdd);
    assert_eq!(settings.desktop_rows.len(), 2);
    assert_eq!(settings.config.desktops.items.len(), 2);
    assert!(settings.desktop_errors.is_empty());
    assert!(settings.save.dirty);
}

#[test]
fn adding_stops_at_eight() {
    let items: Vec<DesktopItem> = (0..8).map(|i| item(&format!("d{i}"))).collect();
    let mut settings = settings(items);
    let _ = settings.update(Message::DesktopAdd);
    assert_eq!(settings.desktop_rows.len(), 8);
    assert_eq!(settings.config.desktops.items.len(), 8);
}

#[test]
fn removing_the_last_desktop_is_refused() {
    let mut settings = settings(vec![item("main")]);
    let _ = settings.update(Message::DesktopRemove(0));
    assert_eq!(settings.desktop_rows.len(), 1);
    assert_eq!(settings.config.desktops.items.len(), 1);
}

#[test]
fn a_valid_field_edit_reaches_the_config() {
    let mut settings = settings(vec![item("main")]);
    let _ = settings.update(Message::DesktopField(0, Field::X, "120".to_owned()));
    assert_eq!(settings.config.desktops.items[0].x, 120.0);
    assert!(settings.save.dirty);
}

#[test]
fn a_duplicate_name_blocks_the_write_and_shows_inline() {
    let mut settings = settings(vec![item("main"), item("work")]);
    let before = settings.config.desktops.items.clone();
    let _ = settings.update(Message::DesktopRename(1, "main".to_owned()));
    assert_eq!(
        settings.config.desktops.items, before,
        "config keeps the old list"
    );
    assert!(
        settings
            .desktop_errors
            .iter()
            .any(|error| error.index == Some(1) && error.field == Field::Name)
    );
    assert!(!settings.save.dirty);
}

#[test]
fn a_valid_rename_reaches_the_config() {
    let mut settings = settings(vec![item("main")]);
    let _ = settings.update(Message::DesktopRename(0, "work".to_owned()));
    assert_eq!(settings.config.desktops.items[0].name, "work");
    assert!(settings.desktop_errors.is_empty());
    assert!(settings.save.dirty);
}

#[test]
fn a_non_finite_number_blocks_the_write() {
    let mut settings = settings(vec![item("main")]);
    let before = settings.config.desktops.items.clone();
    let _ = settings.update(Message::DesktopField(0, Field::X, "NaN".to_owned()));
    assert_eq!(settings.config.desktops.items, before);
    assert!(
        settings
            .desktop_errors
            .iter()
            .any(|error| error.field == Field::X)
    );
}

#[test]
fn resetting_yields_one_main_desktop() {
    let mut settings = settings(vec![item("a"), item("b")]);
    let _ = settings.update(Message::ResetDesktops);
    assert_eq!(settings.desktop_rows.len(), 1);
    assert_eq!(settings.config.desktops.items.len(), 1);
    assert_eq!(settings.config.desktops.items[0].name, "main");
    assert_eq!(settings.config.desktops.items[0].zoom, 1.0);
    assert!(settings.save.dirty);
}
