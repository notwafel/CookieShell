//! Config reload: the watcher result, `msg reload` and the live/restart split.

use std::path::Path;
use std::time::Instant;

use iced::Task;

use crate::app::{App, Message, Role};
use crate::config::Config;
use crate::model::desktops::DesktopSet;
use crate::services::ServiceState;
use crate::surfaces::menu::MenuKind;
use crate::theme::{Theme, resolve_dynamic};

/// Apply a freshly loaded config.
///
/// Geometry fields that need a restart keep their running value; everything
/// else applies at once, the island width is re-synced and every mapped
/// surface is redrawn.
pub fn config_reloaded(app: &mut App, cfg: Config) -> Task<Message> {
    let snapshot = app.feed.snapshot().cloned().unwrap_or_default();
    let geometry = crate::config::geometry_changes(&app.cfg, &cfg);
    if !geometry.is_empty() {
        tracing::warn!(
            fields = %geometry.join(", "),
            "config reload keeps surface geometry; restart cookieshell to apply"
        );
    }
    let cfg = cfg.with_geometry_from(&app.cfg);
    let tray_mode_changed = app.cfg.modules.tray.mode != cfg.modules.tray.mode;
    let weather_changed = app.cfg.modules.weather.latitude != cfg.modules.weather.latitude
        || app.cfg.modules.weather.longitude != cfg.modules.weather.longitude
        || app.cfg.modules.weather.units != cfg.modules.weather.units
        || app.cfg.island.show_weather != cfg.island.show_weather;
    app.theme = Theme::from_config_with(&cfg, resolve_dynamic(&cfg));
    // A changed request restarts the weather stream; drop the old reading so
    // the label does not mix units or coordinates while the new fetch runs.
    // An unrelated reload keeps the reading and the stream alive.
    if weather_changed {
        app.weather = None;
    }
    app.desktop_set = DesktopSet::from_config(&cfg.desktops).with_output(&cfg.bar.output);
    app.desktop_state = app.desktop_set.views(&snapshot, app.desktop_state.active);
    app.last_camera_change = Some(Instant::now());
    app.last_camera = None;
    app.snap_sent = false;
    app.cfg = cfg;
    // `hide_on_fullscreen` is live, but the driftwm handler only reacts when
    // the snapshot itself changes; apply the current decision here.
    let bar = if should_hide_bar(&app.cfg, app.feed.fullscreen().is_some()) {
        let hidden = match app.registry.get(Role::Bar) {
            Some(id) => {
                app.registry.set(Role::Bar, None);
                Task::done(Message::RemoveWindow(id))
            }
            None => Task::none(),
        };
        Task::batch([hidden, super::panel::panel_dismiss(app)])
    } else {
        super::core::reopen_bar(app)
    };
    // The offset is hot-reloadable: move the active line without a refetch.
    let offset = app.cfg.modules.music.lyrics_offset_ms;
    let position = match &app.music {
        ServiceState::Ready(player) => player.position_ms,
        ServiceState::Unavailable(_) => 0,
    };
    app.lyrics.advance(position, offset);
    // The tray subscription is keyed on its mode, so a change restarts it; an
    // open tray menu belongs to the old mode and closes with it.
    let tray_menu_open = app.tray_menu.is_some()
        || app.pending_tray_menu.is_some()
        || (app.menu.open && matches!(app.menu.kind, MenuKind::Tray | MenuKind::TrayList));
    let close = if tray_mode_changed && tray_menu_open {
        super::panel::panel_dismiss(app)
    } else {
        Task::none()
    };
    super::panel::sync_width(app);
    let layout =
        crate::app::surfaces::resize_panel(app).chain(crate::app::surfaces::resize_menu(app));
    Task::batch([close, bar, layout, redraw_mapped(app)])
}

/// Whether a reload should hide the bar right now.
fn should_hide_bar(cfg: &Config, fullscreen: bool) -> bool {
    cfg.bar.hide_on_fullscreen && fullscreen
}

/// Redraw every mapped surface after a live config change.
fn redraw_mapped(app: &App) -> Task<Message> {
    let ids = [Role::Bar, Role::Panel, Role::Scrim, Role::Menu]
        .into_iter()
        .filter_map(|role| app.registry.get(role));
    Task::batch(ids.map(|id| Task::done(Message::RedrawWindow(id))))
}

/// Load a config for `msg reload`; `None` keeps the running config.
pub fn load_config(path: &Path) -> Option<Config> {
    match crate::config::load(path) {
        Ok((cfg, warnings)) => {
            for warning in warnings {
                tracing::warn!("{warning}");
            }
            Some(cfg)
        }
        Err(error) => {
            tracing::warn!("{error}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Message;
    use crate::ipc::proto::{ScreenWindow, StateSnapshot};
    use crate::services::weather::Weather;
    use iced::window::Id;

    #[test]
    fn load_accepts_a_good_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "[bar]\nheight = 44\n").unwrap();
        let cfg = load_config(&path).unwrap();
        assert_eq!(cfg.bar.height, 44);
    }

    #[test]
    fn load_keeps_the_running_config_on_a_bad_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "[bar\n").unwrap();
        assert!(load_config(&path).is_none());
    }

    #[test]
    fn load_keeps_the_running_config_on_a_missing_file() {
        let dir = tempfile::tempdir().unwrap();
        assert!(load_config(&dir.path().join("absent.toml")).is_none());
    }

    fn weather() -> Weather {
        Weather {
            temp_c: 5.0,
            code: 0,
            label: "Clear".to_owned(),
        }
    }

    #[test]
    fn unrelated_reload_keeps_weather() {
        let mut app = App::new(Config::default());
        app.weather = Some(weather());
        let mut cfg = app.cfg.clone();
        cfg.bar.foreground = "#ffffff".to_owned();
        let _ = app.update(Message::ConfigReloaded(Box::new(cfg)));
        assert_eq!(app.weather, Some(weather()));
    }

    #[test]
    fn weather_config_change_clears_weather() {
        let mut app = App::new(Config::default());
        app.weather = Some(weather());
        let mut cfg = app.cfg.clone();
        cfg.modules.weather.units = "imperial".to_owned();
        let _ = app.update(Message::ConfigReloaded(Box::new(cfg)));
        assert!(app.weather.is_none());
    }

    #[test]
    fn reload_keeps_geometry_and_applies_live_values() {
        let mut app = App::new(Config::default());
        let mut cfg = app.cfg.clone();
        cfg.bar.height = 50;
        cfg.bar.font = "JetBrains Mono".to_owned();
        cfg.island.width_expanded = 900;
        cfg.bar.accent = "#ff0000".to_owned();
        cfg.modules.audio.step = 9;
        let _ = app.update(Message::ConfigReloaded(Box::new(cfg)));
        assert_eq!(app.cfg.bar.height, 36, "restart field keeps the old value");
        assert_eq!(app.cfg.bar.font, "Inter");
        assert_eq!(app.cfg.island.width_expanded, 640);
        assert_eq!(app.cfg.bar.accent, "#ff0000", "live field applies");
        assert_eq!(app.cfg.modules.audio.step, 9);
    }

    #[test]
    fn reload_syncs_the_island_width_from_the_kept_geometry() {
        let mut app = App::new(Config::default());
        app.panel.open = true;
        let mut cfg = app.cfg.clone();
        cfg.island.width_expanded = 900;
        let _ = app.update(Message::ConfigReloaded(Box::new(cfg)));
        assert_eq!(app.island.target, 640.0);
    }

    #[test]
    fn tray_mode_change_closes_an_open_tray_menu() {
        let mut app = App::new(Config::default());
        app.tray_menu = Some(("svc".to_owned(), "/menu".to_owned()));
        app.menu.open = true;
        app.menu.kind = MenuKind::Tray;
        let mut cfg = app.cfg.clone();
        cfg.modules.tray.mode = "off".to_owned();
        let _ = app.update(Message::ConfigReloaded(Box::new(cfg)));
        assert!(!app.menu.open);
        assert!(app.tray_menu.is_none());
    }

    #[test]
    fn unrelated_reload_keeps_the_tray_menu() {
        let mut app = App::new(Config::default());
        app.tray_menu = Some(("svc".to_owned(), "/menu".to_owned()));
        app.menu.open = true;
        app.menu.kind = MenuKind::Tray;
        let mut cfg = app.cfg.clone();
        cfg.bar.accent = "#ff0000".to_owned();
        let _ = app.update(Message::ConfigReloaded(Box::new(cfg)));
        assert!(app.menu.open);
        assert!(app.tray_menu.is_some());
    }

    #[test]
    fn tray_mode_change_clears_a_pending_tray_menu() {
        let mut app = App::new(Config::default());
        app.pending_tray_menu = Some(("svc".to_owned(), "/menu".to_owned()));
        let mut cfg = app.cfg.clone();
        cfg.modules.tray.mode = "off".to_owned();
        let _ = app.update(Message::ConfigReloaded(Box::new(cfg)));
        assert!(app.pending_tray_menu.is_none());
    }

    #[test]
    fn hide_decision_needs_both_the_flag_and_a_fullscreen_window() {
        let mut cfg = Config::default();
        assert!(should_hide_bar(&cfg, true));
        assert!(!should_hide_bar(&cfg, false));
        cfg.bar.hide_on_fullscreen = false;
        assert!(!should_hide_bar(&cfg, true));
    }

    #[test]
    fn reload_applies_hide_on_fullscreen_both_ways() {
        let mut app = App::new(Config::default());
        app.registry.set(Role::Bar, Some(Id::unique()));
        let _ = app.update(Message::Driftwm(StateSnapshot {
            fullscreen: Some(ScreenWindow::default()),
            ..Default::default()
        }));
        assert_eq!(app.registry.get(Role::Bar), None);

        // Turning the option off reopens the bar even though the fullscreen
        // snapshot has not changed.
        let mut cfg = app.cfg.clone();
        cfg.bar.hide_on_fullscreen = false;
        let _ = app.update(Message::ConfigReloaded(Box::new(cfg)));
        assert!(app.registry.get(Role::Bar).is_some());

        // Turning it back on hides the mapped bar again.
        let mut cfg = app.cfg.clone();
        cfg.bar.hide_on_fullscreen = true;
        let _ = app.update(Message::ConfigReloaded(Box::new(cfg)));
        assert_eq!(app.registry.get(Role::Bar), None);
    }
}
