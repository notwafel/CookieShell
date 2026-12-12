//! Config load, path resolution and reload classification tests.

use super::*;
use std::path::Path;

#[test]
fn missing_file_yields_defaults() {
    let (cfg, warnings) = load_or_default(Path::new("/nonexistent/cookieshell.toml"));
    assert_eq!(cfg.bar.height, 36);
    assert!(warnings.is_empty());
}

#[test]
fn partial_toml_keeps_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("config.toml");
    std::fs::write(&p, "[bar]\nheight = 44\n").unwrap();
    let (cfg, _) = load(&p).unwrap();
    assert_eq!(cfg.bar.height, 44);
    assert_eq!(cfg.bar.margin, 8);
}

#[test]
fn unknown_key_is_warning_not_error() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("config.toml");
    std::fs::write(&p, "[bar]\nheight = 40\nnonsense = 1\n").unwrap();
    let (cfg, warnings) = load(&p).unwrap();
    assert_eq!(cfg.bar.height, 40);
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].contains("nonsense"));
}

#[test]
fn unknown_island_tabs_warn_and_are_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("config.toml");
    std::fs::write(&p, "[island]\ntabs = [\"today\", \"wat\", \"Music\"]\n").unwrap();
    let (cfg, warnings) = load(&p).unwrap();
    assert_eq!(
        cfg.island.tabs,
        vec!["today".to_owned(), "Music".to_owned()]
    );
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].contains("wat"));
}

#[test]
fn malformed_toml_is_parse_error() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("config.toml");
    std::fs::write(&p, "[bar\n").unwrap();
    assert!(matches!(load(&p), Err(ConfigError::Parse { .. })));
}

#[test]
fn type_mismatch_is_parse_error() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("config.toml");
    std::fs::write(&p, "[bar]\nheight = \"tall\"\n").unwrap();
    assert!(matches!(load(&p), Err(ConfigError::Parse { .. })));
}

#[test]
fn path_prefers_xdg_config_home() {
    let path = path_from(
        Some(std::ffi::OsStr::new("/xdg")),
        Some(std::ffi::OsStr::new("/home/u")),
    );
    assert_eq!(path, PathBuf::from("/xdg/cookieshell/config.toml"));
}

#[test]
fn path_falls_back_to_home_config() {
    let path = path_from(None, Some(std::ffi::OsStr::new("/home/u")));
    assert_eq!(
        path,
        PathBuf::from("/home/u/.config/cookieshell/config.toml")
    );
}

#[test]
fn path_ignores_empty_xdg() {
    let path = path_from(
        Some(std::ffi::OsStr::new("")),
        Some(std::ffi::OsStr::new("/home/u")),
    );
    assert_eq!(
        path,
        PathBuf::from("/home/u/.config/cookieshell/config.toml")
    );
}

#[test]
fn path_without_env_is_relative() {
    let path = path_from(None, None);
    assert_eq!(path, PathBuf::from("./cookieshell/config.toml"));
}

#[test]
fn reload_kind_flags_geometry() {
    let a = Config::default();
    let mut b = a.clone();
    assert_eq!(reload_kind(&a, &b), ReloadKind::Live);
    b.bar.height = 50;
    assert_eq!(reload_kind(&a, &b), ReloadKind::NeedsRestart("bar.height"));
    b = a.clone();
    b.bar.foreground = "#ffffff".into();
    assert_eq!(reload_kind(&a, &b), ReloadKind::Live);
}

#[test]
fn reload_kind_flags_margin() {
    let a = Config::default();
    let mut b = a.clone();
    b.bar.margin = 12;
    assert_eq!(reload_kind(&a, &b), ReloadKind::NeedsRestart("bar.margin"));
}

#[test]
fn reload_kind_reports_first_restart_field() {
    let a = Config::default();
    let mut b = a.clone();
    b.bar.font = "JetBrains Mono".into();
    b.bar.font_size = 15.0;
    assert_eq!(reload_kind(&a, &b), ReloadKind::NeedsRestart("bar.font"));
    b = a.clone();
    b.island.width_collapsed = 300;
    b.island.width_expanded = 600;
    assert_eq!(
        reload_kind(&a, &b),
        ReloadKind::NeedsRestart("island.width_collapsed")
    );
}

#[test]
fn reload_kind_flags_output_and_expanded_width() {
    let a = Config::default();
    let mut b = a.clone();
    b.bar.output = "DP-1".into();
    assert_eq!(reload_kind(&a, &b), ReloadKind::NeedsRestart("bar.output"));
    b = a.clone();
    b.island.width_expanded = 700;
    assert_eq!(
        reload_kind(&a, &b),
        ReloadKind::NeedsRestart("island.width_expanded")
    );
}

#[test]
fn geometry_changes_names_every_restart_field() {
    let old = Config::default();
    let mut new = old.clone();
    new.bar.height = 44;
    new.bar.margin = 12;
    new.bar.output = "DP-1".into();
    new.bar.font = "JetBrains Mono".into();
    new.bar.font_size = 15.0;
    new.island.width_collapsed = 300;
    new.island.width_expanded = 700;
    assert_eq!(
        geometry_changes(&old, &new),
        vec![
            "bar.height",
            "bar.margin",
            "bar.output",
            "bar.font",
            "bar.font_size",
            "island.width_collapsed",
            "island.width_expanded",
        ]
    );
    assert!(geometry_changes(&old, &old).is_empty());
}

#[test]
fn geometry_from_keeps_geometry_and_applies_live_values() {
    let old = Config::default();
    let mut new = old.clone();
    new.bar.height = 44;
    new.bar.margin = 12;
    new.bar.output = "DP-1".into();
    new.bar.font = "JetBrains Mono".into();
    new.bar.font_size = 15.0;
    new.island.width_collapsed = 300;
    new.island.width_expanded = 700;
    new.bar.foreground = "#ffffff".into();
    new.bar.accent = "#ff0000".into();
    new.island.radius = 30;
    new.island.show_weather = false;
    new.desktops.mode = "fixed".into();
    new.modules.audio.step = 9;
    new.modules.music.lyrics_offset_ms = 150;
    new.modules.tray.mode = "off".into();

    let kept = new.clone().with_geometry_from(&old);
    assert_eq!(kept.bar.height, old.bar.height);
    assert_eq!(kept.bar.margin, old.bar.margin);
    assert_eq!(kept.bar.output, old.bar.output);
    assert_eq!(kept.bar.font, old.bar.font);
    assert_eq!(kept.bar.font_size, old.bar.font_size);
    assert_eq!(kept.island.width_collapsed, old.island.width_collapsed);
    assert_eq!(kept.island.width_expanded, old.island.width_expanded);

    assert_eq!(kept.bar.foreground, "#ffffff");
    assert_eq!(kept.bar.accent, "#ff0000");
    assert_eq!(kept.island.radius, 30);
    assert!(!kept.island.show_weather);
    assert_eq!(kept.desktops.mode, "fixed");
    assert_eq!(kept.modules.audio.step, 9);
    assert_eq!(kept.modules.music.lyrics_offset_ms, 150);
    assert_eq!(kept.modules.tray.mode, "off");
}

#[test]
fn nested_sections_parse_without_warnings() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("config.toml");
    std::fs::write(
        &p,
        "[island]\nwidth_expanded = 700\n\n\
         [[desktops.items]]\nname = \"main\"\nlabel = \"1\"\nx = 100.0\ny = -50.0\n\n\
         [modules.weather]\nlatitude = 52.0\n\n[modules.tray]\nmode = \"off\"\n",
    )
    .unwrap();
    let (cfg, warnings) = load(&p).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(cfg.island.width_expanded, 700);
    assert_eq!(cfg.desktops.items.len(), 1);
    assert_eq!(cfg.desktops.items[0].x, 100.0);
    assert_eq!(cfg.desktops.items[0].zoom, 1.0);
    assert_eq!(cfg.modules.weather.latitude, 52.0);
    assert_eq!(cfg.modules.weather.units, "metric");
    assert_eq!(cfg.modules.tray.mode, "off");
    assert_eq!(cfg.modules.tray.max_items, 8);
}
