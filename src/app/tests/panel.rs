//! Panel open/close, tabs and island width tests.

use super::*;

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
fn lyrics_toggle_requests_the_lyrics_height() {
    use crate::app::surfaces::resize_request;

    let mut app = App::new(Config::default());
    let _ = app.update(Message::IslandToggle);
    let panel = app.registry.pending(Role::Panel).expect("panel reserved");
    let _ = app.update(Message::ShellAppeared(shell(panel)));
    let _ = app.update(Message::IslandTab(crate::tabs::Tab::Music));

    let _ = app.update(Message::LyricsToggle);
    let request = resize_request(&app).expect("mapped panel");
    assert_eq!(request.id, panel);
    assert_eq!(request.height, crate::tabs::lyrics_height());

    let _ = app.update(Message::LyricsToggle);
    let request = resize_request(&app).expect("mapped panel");
    assert_eq!(request.height, crate::tabs::Tab::Music.height());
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
fn switching_tab_while_open_keeps_one_reservation() {
    let mut app = App::new(Config::default());
    let _ = app.update(Message::IslandToggle);
    let _ = app.update(Message::IslandTab(crate::tabs::Tab::System));
    assert_eq!(app.panel.tab, crate::tabs::Tab::System);
    assert!(app.registry.has_pending(Role::Panel));
    assert!(app.registry.has_pending(Role::Scrim));
}
