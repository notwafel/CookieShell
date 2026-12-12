use super::*;
use crate::config::Config;
use crate::services::weather::Weather;

use iced::Length;
use iced::advanced::Widget as _;
use iced::widget::{Stack, container, text};

fn theme() -> Theme {
    Theme::from_config(&Config::default())
}

fn sample(temp: Option<&str>, volume: Option<u8>) -> IslandModel {
    IslandModel {
        width: 320.0,
        date: "Fri · 11/12".to_owned(),
        time: "18:59".to_owned(),
        temp: temp.map(str::to_owned),
        volume,
    }
}

fn audio(volume: u8) -> ServiceState<crate::services::audio::AudioState> {
    ServiceState::Ready(crate::services::audio::AudioState {
        volume,
        muted: false,
        mic_volume: 0,
        mic_muted: false,
        mic_available: false,
    })
}

#[test]
fn weather_badge_does_not_size_the_label() {
    let size = 13.0;
    let label = container(text("Overcast 3°").size(size)).center_y(badge_height(size));
    let badge = crate::widgets::shape_fill(theme().shape, badge_height(size), iced::Color::WHITE);
    let stack: Stack<'_, Message> = Stack::new().push(label).push_under(badge);
    let hint = stack.size();

    // The badge is `Fill`; if it were the base layer these would not be Shrink.
    assert_eq!(hint.width, Length::Shrink);
    assert_eq!(hint.height, Length::Shrink);
    assert!(badge_height(size) >= size);
}

#[test]
fn builds_with_every_part_and_with_none() {
    let full = sample(Some("Overcast 3°"), Some(45));
    let _ = collapsed(&full, &theme());
    let bare = sample(None, None);
    let _ = collapsed(&bare, &theme());
}

#[test]
fn island_model_reads_clock_weather_and_volume() {
    let mut app = App::new(Config::default());
    app.clock_date = "Fri · 11/12".to_owned();
    app.clock_time = "18:59".to_owned();
    app.weather = Some(Weather {
        temp_c: 2.6,
        code: 3,
        label: "Overcast".to_owned(),
    });
    app.audio = audio(45);

    let model = model(&app);
    assert_eq!(model.width, 320.0);
    assert_eq!(model.date, "Fri · 11/12");
    assert_eq!(model.time, "18:59");
    assert_eq!(model.temp.as_deref(), Some("Overcast 3°"));
    assert_eq!(model.volume, Some(45));
}

#[test]
fn island_model_hides_disabled_parts() {
    let mut app = App::new(Config::default());
    app.cfg.island.show_weather = false;
    app.cfg.island.show_volume = false;
    app.weather = Some(Weather {
        temp_c: 2.6,
        code: 3,
        label: "Overcast".to_owned(),
    });
    app.audio = audio(45);

    let model = model(&app);
    assert_eq!(model.temp, None);
    assert_eq!(model.volume, None);
}

#[test]
fn toggling_the_panel_animates_the_width() {
    let mut app = App::new(Config::default());
    let _ = app.update(Message::IslandToggle);
    assert_eq!(app.island.target, 640.0);
    let _ = app.update(Message::IslandToggle);
    assert_eq!(app.island.target, 320.0);
}

#[test]
fn quick_menu_offers_mute_only_without_a_player() {
    fn audio(muted: bool) -> ServiceState<crate::services::audio::AudioState> {
        ServiceState::Ready(crate::services::audio::AudioState {
            volume: 50,
            muted,
            mic_volume: 50,
            mic_muted: false,
            mic_available: true,
        })
    }

    let mut app = App::new(Config::default());
    app.audio = audio(false);
    let menu = quick_menu(&app);
    assert_eq!(menu.entries.len(), 1);
    assert_eq!(menu.entries[0].label, "Mute");

    app.audio = audio(true);
    assert_eq!(quick_menu(&app).entries[0].label, "Unmute");
}

#[test]
fn quick_menu_play_pause_follows_the_player() {
    fn audio() -> ServiceState<crate::services::audio::AudioState> {
        ServiceState::Ready(crate::services::audio::AudioState {
            volume: 50,
            muted: false,
            mic_volume: 50,
            mic_muted: false,
            mic_available: true,
        })
    }

    fn player(status: Playback) -> ServiceState<crate::services::mpris::PlayerState> {
        ServiceState::Ready(crate::services::mpris::PlayerState {
            status,
            title: "Song".to_owned(),
            artist: "Band".to_owned(),
            album: String::new(),
            art_url: None,
            art: None,
            position_ms: 0,
            length_ms: Some(60_000),
            can_go_next: true,
            can_go_previous: true,
        })
    }

    let mut app = App::new(Config::default());
    app.audio = audio();
    app.music = player(Playback::Playing);
    let menu = quick_menu(&app);
    assert_eq!(menu.entries[0].label, "Pause");
    assert!(menu.entries[1].separator);
    assert_eq!(menu.entries[2].label, "Mute");
    assert!(matches!(
        menu.entries[0].on_press,
        Some(Message::MusicAction(mpris::Command::PlayPause))
    ));

    app.music = player(Playback::Paused);
    assert_eq!(quick_menu(&app).entries[0].label, "Play");

    app.music = ServiceState::Unavailable("no player");
    let menu = quick_menu(&app);
    assert_eq!(menu.entries.len(), 1);
    assert_eq!(menu.entries[0].label, "Mute");

    // A player without audio keeps Play/Pause and drops the dead Mute row.
    app.music = player(Playback::Paused);
    app.audio = ServiceState::Unavailable("no wpctl");
    let menu = quick_menu(&app);
    assert_eq!(menu.entries.len(), 1);
    assert_eq!(menu.entries[0].label, "Play");
}
