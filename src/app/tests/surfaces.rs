//! Surface lifecycle, fullscreen hiding and bar settings tests.

use super::*;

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
fn shell_appeared_falls_back_to_bar() {
    let mut app = App::new(Config::default());
    let id = Id::unique();
    let _ = app.update(Message::ShellAppeared(shell(id)));
    assert_eq!(app.registry.get(Role::Bar), Some(id));
}

#[test]
fn reserved_non_bar_surface_is_not_the_bar() {
    let mut app = App::new(Config::default());
    // A menu surface maps only while the menu is open; the point here is that
    // its appearance must not be mistaken for the bar.
    app.menu.open = true;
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
