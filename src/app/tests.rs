//! Application state tests.

use super::*;
use crate::config::DesktopItem;
use crate::ipc::proto::{OutputInfo, ScreenWindow, StateSnapshot};
use iced_exwlshell::shell::ShellInfo;
use std::time::Duration;

fn shell(id: Id) -> ShellInfo {
    ShellInfo {
        window: id,
        shell: ShellType::LayerShell,
    }
}

#[test]
fn bar_settings_match_config() {
    let mut cfg = Config::default();
    cfg.bar.height = 40;
    cfg.bar.margin = 6;
    let s = bar_layer_settings(&cfg);
    assert_eq!(s.exclusive_zone, 40);
    assert_eq!(s.margin.top, 6);
    assert_eq!(s.size, LayerSize::fill_width(40));
}

#[test]
fn offline_feed_keeps_ui_alive() {
    let mut app = App::new(Config::default());
    let _ = app.update(Message::DriftwmOffline);
    assert!(matches!(app.feed, FeedState::Offline));
    assert!(app.desktop_state.views.is_empty());
}

#[test]
fn active_desktop_follows_bar_output_camera() {
    let mut cfg = Config::default();
    cfg.bar.output = "DP-2".to_owned();
    cfg.desktops.items = vec![
        DesktopItem {
            name: "one".to_owned(),
            label: "1".to_owned(),
            x: 0.0,
            y: 0.0,
            zoom: 1.0,
        },
        DesktopItem {
            name: "two".to_owned(),
            label: "2".to_owned(),
            x: 2000.0,
            y: 0.0,
            zoom: 1.0,
        },
    ];
    let mut app = App::new(cfg);
    let snapshot = StateSnapshot {
        camera: Some([0.0, 0.0]),
        outputs: vec![OutputInfo {
            name: "DP-2".to_owned(),
            camera: [2000.0, 0.0],
            ..Default::default()
        }],
        ..Default::default()
    };
    let _ = app.update(Message::Driftwm(snapshot));
    assert_eq!(app.desktop_state.active, Some(1));
}

#[test]
fn camera_change_resets_snap_idle_timer() {
    let mut app = App::new(Config::default());
    let before = Instant::now() - Duration::from_secs(10);
    app.snap_sent = true;
    app.last_camera = Some([0.0, 0.0]);
    app.last_camera_change = Some(before);
    let snapshot = StateSnapshot {
        camera: Some([100.0, 0.0]),
        ..Default::default()
    };
    let _ = app.update(Message::Driftwm(snapshot));
    assert!(!app.snap_sent);
    assert_eq!(app.last_camera, Some([100.0, 0.0]));
    let after = app.last_camera_change.unwrap();
    assert!(after > before, "camera change restarts the idle clock");
}

fn snap_app(idle_ms: u64) -> App {
    let mut cfg = Config::default();
    cfg.desktops.mode = "fixed".to_owned();
    cfg.desktops.snap_back = true;
    cfg.desktops.idle_ms = idle_ms;
    cfg.desktops.items = vec![DesktopItem {
        name: "one".to_owned(),
        label: "1".to_owned(),
        x: 0.0,
        y: 0.0,
        zoom: 1.0,
    }];
    let mut app = App::new(cfg);
    let _ = app.update(Message::Driftwm(StateSnapshot {
        camera: Some([0.0, 0.0]),
        ..Default::default()
    }));
    let _ = app.update(Message::Driftwm(StateSnapshot {
        camera: Some([5000.0, 0.0]),
        ..Default::default()
    }));
    assert_eq!(app.desktop_state.active, Some(0));
    app
}

#[test]
fn fixed_mode_does_not_snap_before_idle() {
    let mut app = snap_app(60_000);
    let _ = app.update(Message::Tick);
    assert!(!app.snap_sent, "first tick must not snap");
}

#[test]
fn fixed_mode_snaps_once_after_idle() {
    let mut app = snap_app(0);
    let _ = app.update(Message::Tick);
    assert!(app.snap_sent, "past idle_ms the snap is sent once");
    let after_snap = app.last_camera_change;

    let _ = app.update(Message::Tick);
    assert_eq!(app.last_camera_change, after_snap, "guard blocks a repeat");
}

#[test]
fn offline_resets_snap_guard_and_rearms() {
    let mut app = snap_app(0);
    let _ = app.update(Message::Tick);
    assert!(app.snap_sent);

    let _ = app.update(Message::DriftwmOffline);
    assert!(!app.snap_sent);

    // Reconnect with the same camera: the idle clock restarted at offline
    // and must still drive a second snap attempt.
    let _ = app.update(Message::Driftwm(StateSnapshot {
        camera: Some([5000.0, 0.0]),
        ..Default::default()
    }));
    assert_eq!(app.last_camera, Some([5000.0, 0.0]));
    let _ = app.update(Message::Tick);
    assert!(app.snap_sent, "snap is attempted again after reconnect");
}

#[test]
fn shell_appeared_falls_back_to_bar() {
    let mut app = App::new(Config::default());
    let id = Id::unique();
    let _ = app.update(Message::ShellAppeared(shell(id)));
    assert_eq!(app.registry.get(Role::Bar), Some(id));
}

#[test]
fn reserved_non_bar_surface_is_not_the_bar() {
    let mut app = App::new(Config::default());
    let id = app.registry.reserve(Role::Menu);
    let _ = app.update(Message::ShellAppeared(shell(id)));
    assert_eq!(app.registry.get(Role::Menu), Some(id));
    assert_eq!(app.registry.get(Role::Bar), None);
}

#[test]
fn fullscreen_hides_open_bar() {
    let mut app = App::new(Config::default());
    let bar = app.registry.reserve(Role::Bar);
    let _ = app.update(Message::ShellAppeared(shell(bar)));
    assert_eq!(app.registry.get(Role::Bar), Some(bar));

    let snapshot = StateSnapshot {
        fullscreen: Some(ScreenWindow::default()),
        ..Default::default()
    };
    let _ = app.update(Message::Driftwm(snapshot));
    assert_eq!(app.registry.get(Role::Bar), None);
}

#[test]
fn island_toggle_reserves_panel_and_scrim() {
    let mut app = App::new(Config::default());
    let _ = app.update(Message::IslandToggle);
    assert!(app.panel.open);
    assert!(app.registry.has_pending(Role::Panel));
    assert!(app.registry.has_pending(Role::Scrim));
    assert_eq!(app.island.target, 640.0);

    let _ = app.update(Message::IslandToggle);
    assert!(!app.panel.open);
    assert!(!app.registry.has_pending(Role::Panel));
    assert!(!app.registry.has_pending(Role::Scrim));
    assert_eq!(app.island.target, 320.0);
}

#[test]
fn escape_closes_the_panel() {
    let mut app = App::new(Config::default());
    let _ = app.update(Message::IslandToggle);
    let panel = app.registry.pending(Role::Panel).expect("panel reserved");
    let scrim = app.registry.pending(Role::Scrim).expect("scrim reserved");
    let _ = app.update(Message::Escape);
    assert!(!app.panel.open);
    assert_eq!(app.registry.role(panel), None);
    assert_eq!(app.registry.role(scrim), None);
    assert_eq!(app.registry.pending(Role::Panel), None);
    assert_eq!(app.registry.pending(Role::Scrim), None);
}

#[test]
fn late_shell_appearance_after_close_is_not_mapped() {
    use crate::app::surfaces::{ShellAction, appeared_action};

    let mut app = App::new(Config::default());
    let bar = app.registry.reserve(Role::Bar);
    let _ = app.update(Message::ShellAppeared(shell(bar)));
    let _ = app.update(Message::IslandToggle);
    let panel = app.registry.pending(Role::Panel).expect("panel reserved");
    let scrim = app.registry.pending(Role::Scrim).expect("scrim reserved");
    let _ = app.update(Message::Escape);

    for id in [panel, scrim] {
        assert_eq!(appeared_action(&app, id), ShellAction::Close);
        let _ = app.update(Message::ShellAppeared(shell(id)));
        assert_eq!(app.registry.role(id), None);
    }
    assert_eq!(app.registry.get(Role::Panel), None);
    assert_eq!(app.registry.get(Role::Scrim), None);
}

#[test]
fn unknown_shell_is_closed_once_bar_is_mapped() {
    use crate::app::surfaces::{ShellAction, appeared_action};

    let mut app = App::new(Config::default());
    let bar = app.registry.reserve(Role::Bar);
    let _ = app.update(Message::ShellAppeared(shell(bar)));
    let stray = Id::unique();
    assert_eq!(appeared_action(&app, stray), ShellAction::Close);
    let _ = app.update(Message::ShellAppeared(shell(stray)));
    assert_eq!(app.registry.role(stray), None);
    assert_eq!(app.registry.get(Role::Bar), Some(bar));
}

#[test]
fn tab_switch_requests_the_new_panel_height() {
    use crate::app::surfaces::resize_request;

    let mut app = App::new(Config::default());
    let _ = app.update(Message::IslandToggle);
    let panel = app.registry.pending(Role::Panel).expect("panel reserved");
    let _ = app.update(Message::ShellAppeared(shell(panel)));

    let before = resize_request(&app).expect("mapped panel").height;
    assert_eq!(before, crate::tabs::Tab::Today.height());

    let _ = app.update(Message::IslandTab(crate::tabs::Tab::System));
    let after = resize_request(&app).expect("mapped panel");
    assert_eq!(after.id, panel);
    assert_eq!(after.height, crate::tabs::Tab::System.height());
    assert_ne!(after.height, before);
}

#[test]
fn appear_resize_uses_the_current_tab_height() {
    use crate::app::surfaces::resize_request;

    let mut app = App::new(Config::default());
    let _ = app.update(Message::IslandToggle);
    let panel = app.registry.pending(Role::Panel).expect("panel reserved");
    let _ = app.update(Message::IslandTab(crate::tabs::Tab::About));
    let _ = app.update(Message::ShellAppeared(shell(panel)));

    let request = resize_request(&app).expect("mapped panel");
    assert_eq!(request.id, panel);
    assert_eq!(request.height, crate::tabs::Tab::About.height());
}

#[test]
fn fullscreen_closes_an_open_panel_and_scrim() {
    let mut app = App::new(Config::default());
    let _ = app.update(Message::IslandToggle);
    let panel = app.registry.pending(Role::Panel).expect("panel reserved");
    let scrim = app.registry.pending(Role::Scrim).expect("scrim reserved");

    let _ = app.update(Message::Driftwm(StateSnapshot {
        fullscreen: Some(ScreenWindow::default()),
        ..Default::default()
    }));
    assert!(!app.panel.open);
    assert_eq!(app.registry.role(panel), None);
    assert_eq!(app.registry.role(scrim), None);
}

#[test]
fn fullscreen_close_before_bar_exists_does_not_adopt_surfaces_as_the_bar() {
    use crate::app::surfaces::{ShellAction, appeared_action};

    let mut app = App::new(Config::default());
    let _ = app.update(Message::IslandToggle);
    let panel = app.registry.pending(Role::Panel).expect("panel reserved");
    let scrim = app.registry.pending(Role::Scrim).expect("scrim reserved");
    assert_eq!(app.registry.get(Role::Bar), None);

    let _ = app.update(Message::Driftwm(StateSnapshot {
        fullscreen: Some(ScreenWindow::default()),
        ..Default::default()
    }));
    assert!(!app.panel.open);

    for id in [panel, scrim] {
        assert_eq!(appeared_action(&app, id), ShellAction::Close);
        let _ = app.update(Message::ShellAppeared(shell(id)));
        assert_eq!(app.registry.role(id), None);
    }
    assert_eq!(app.registry.get(Role::Bar), None);
    assert_eq!(app.registry.get(Role::Panel), None);
    assert_eq!(app.registry.get(Role::Scrim), None);
}

#[test]
fn fullscreen_refuses_to_open_the_panel() {
    let mut app = App::new(Config::default());
    let _ = app.update(Message::Driftwm(StateSnapshot {
        fullscreen: Some(ScreenWindow::default()),
        ..Default::default()
    }));
    let _ = app.update(Message::IslandToggle);
    assert!(!app.panel.open);
    assert_eq!(app.registry.get(Role::Panel), None);
    assert!(!app.registry.has_pending(Role::Panel));
    assert!(!app.registry.has_pending(Role::Scrim));
    assert_eq!(app.island.target, 320.0);
}

#[test]
fn switching_tab_while_open_keeps_one_reservation() {
    let mut app = App::new(Config::default());
    let _ = app.update(Message::IslandToggle);
    let _ = app.update(Message::IslandTab(crate::tabs::Tab::System));
    assert_eq!(app.panel.tab, crate::tabs::Tab::System);
    assert!(app.registry.has_pending(Role::Panel));
    assert!(app.registry.has_pending(Role::Scrim));
}
