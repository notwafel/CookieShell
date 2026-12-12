//! Power, island and tray menu lifecycle tests.

use super::*;

#[test]
fn opening_the_power_menu_reserves_menu_and_scrim() {
    let mut app = App::new(Config::default());
    let _ = app.update(Message::OpenPowerMenu);
    assert!(app.menu.open);
    assert_eq!(app.menu.kind, crate::surfaces::menu::MenuKind::Power);
    assert!(app.registry.has_pending(Role::Menu));
    assert!(app.registry.has_pending(Role::Scrim));
    assert!(!app.panel.open);
}

#[test]
fn escape_closes_the_menu_and_the_scrim() {
    let mut app = App::new(Config::default());
    let _ = app.update(Message::OpenPowerMenu);
    let menu = app.registry.pending(Role::Menu).expect("menu reserved");
    let scrim = app.registry.pending(Role::Scrim).expect("scrim reserved");
    let _ = app.update(Message::Escape);
    assert!(!app.menu.open);
    assert_eq!(app.registry.role(menu), None);
    assert_eq!(app.registry.role(scrim), None);
}

#[test]
fn opening_the_panel_closes_the_menu() {
    let mut app = App::new(Config::default());
    let _ = app.update(Message::OpenPowerMenu);
    let menu = app.registry.pending(Role::Menu).expect("menu reserved");
    let _ = app.update(Message::IslandToggle);
    assert!(app.panel.open);
    assert!(!app.menu.open);
    assert_eq!(app.registry.role(menu), None);
    assert!(app.registry.has_pending(Role::Panel));
}

#[test]
fn power_action_arms_then_the_label_asks_for_confirmation() {
    let mut app = App::new(Config::default());
    let _ = app.update(Message::OpenPowerMenu);
    let _ = app.update(Message::PowerAction(crate::services::power::Action::Reboot));
    assert!(app.pending_confirm.is_some());
    assert!(
        app.menu
            .entries
            .iter()
            .any(|entry| entry.label == "Reboot?")
    );
}

#[test]
fn a_foreground_message_clears_the_armed_confirmation() {
    let mut app = App::new(Config::default());
    let _ = app.update(Message::OpenPowerMenu);
    let _ = app.update(Message::PowerAction(crate::services::power::Action::Reboot));
    assert!(app.pending_confirm.is_some());

    let _ = app.update(Message::MuteToggle);
    assert!(app.pending_confirm.is_none());
}

#[test]
fn tick_keeps_the_armed_confirmation() {
    let mut app = App::new(Config::default());
    let _ = app.update(Message::OpenPowerMenu);
    let _ = app.update(Message::PowerAction(crate::services::power::Action::Reboot));
    let _ = app.update(Message::Tick);
    assert!(app.pending_confirm.is_some());
}

#[test]
fn a_service_poll_keeps_the_armed_confirmation() {
    let mut app = App::new(Config::default());
    let _ = app.update(Message::OpenPowerMenu);
    let _ = app.update(Message::PowerAction(crate::services::power::Action::Reboot));
    assert!(app.pending_confirm.is_some());

    let _ = app.update(Message::Audio(ServiceState::Unavailable("no wpctl")));
    assert!(app.pending_confirm.is_some());
}

#[test]
fn island_menu_opens_for_audio_or_music() {
    fn player() -> ServiceState<crate::services::mpris::PlayerState> {
        ServiceState::Ready(crate::services::mpris::PlayerState {
            status: crate::services::mpris::Playback::Paused,
            title: "Song".to_owned(),
            artist: String::new(),
            album: String::new(),
            art_url: None,
            art: None,
            position_ms: 0,
            length_ms: None,
            can_go_next: false,
            can_go_previous: false,
        })
    }

    fn audio() -> ServiceState<crate::services::audio::AudioState> {
        ServiceState::Ready(crate::services::audio::AudioState {
            volume: 50,
            muted: false,
            mic_volume: 0,
            mic_muted: false,
            mic_available: false,
        })
    }

    let mut app = App::new(Config::default());
    let _ = app.update(Message::OpenIslandMenu);
    assert!(!app.menu.open);

    app.music = player();
    let _ = app.update(Message::OpenIslandMenu);
    assert!(app.menu.open);

    app.menu.open = false;
    app.music = ServiceState::Unavailable("no player");
    app.audio = audio();
    let _ = app.update(Message::OpenIslandMenu);
    assert!(app.menu.open);
}
