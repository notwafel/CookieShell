//! Collapsed island: date, clock, weather and volume.

use iced::widget::{container, mouse_area, row, text};
use iced::{Alignment, Background, Border, Element, Length};

use crate::app::{App, Message};
use crate::model::island::{IslandModel, weather_text};
use crate::services::ServiceState;
use crate::services::mpris::{self, Playback};
use crate::surfaces::menu::{MenuEntry, MenuKind, MenuState};
use crate::theme::Theme;
use crate::widgets::icon::{self, VOLUME};

/// Assemble the island view model from app state. Hidden modules become
/// `None`, so the row keeps its height instead of collapsing to an empty part.
pub fn model(app: &App) -> IslandModel {
    IslandModel {
        width: app.island.width.value,
        date: app.clock_date.clone(),
        time: app.clock_time.clone(),
        temp: if app.cfg.island.show_weather {
            app.weather.as_ref().map(weather_text)
        } else {
            None
        },
        volume: if app.cfg.island.show_volume {
            match &app.audio {
                ServiceState::Ready(audio) => Some(audio.volume),
                ServiceState::Unavailable(_) => None,
            }
        } else {
            None
        },
    }
}

/// Collapsed island; click anywhere toggles the panel.
///
/// The container height is the bar height whether or not weather or volume
/// are present, so a missing module never resizes the island.
pub fn collapsed<'a>(model: &IslandModel, theme: &'a Theme) -> Element<'a, Message> {
    let size = theme.text.size;
    let fg = theme.palette.fg;
    let muted = theme.palette.muted;
    let bg = theme.palette.bg;
    let border = theme.palette.border;
    let radius = theme.metrics.island_radius;
    let height = theme.metrics.bar_height;
    let padding = (theme.metrics.bar_padding / 2.0) as u16;
    let spacing = f32::from(padding);

    let mut parts = row![
        text(model.date.clone()).size(size).color(muted),
        text(model.time.clone()).size(size).color(fg),
    ]
    .align_y(Alignment::Center)
    .spacing(spacing);

    if let Some(weather) = &model.temp {
        parts = parts.push(text(weather.clone()).size(size).color(muted));
    }

    if let Some(volume) = model.volume {
        parts = parts.push(
            row![
                icon::icon(VOLUME, size, muted),
                text(format!("{volume}%")).size(size).color(muted),
            ]
            .align_y(Alignment::Center)
            .spacing(4),
        );
    }

    mouse_area(
        container(parts)
            .width(Length::Fixed(model.width))
            .center_y(Length::Fixed(height))
            .align_x(iced::alignment::Horizontal::Center)
            .padding([0, padding])
            .clip(true)
            .style(move |_| container::Style {
                text_color: Some(fg),
                background: Some(Background::Color(bg)),
                border: Border {
                    color: border,
                    width: 1.0,
                    radius: radius.into(),
                },
                ..container::Style::default()
            }),
    )
    .on_press(Message::IslandToggle)
    .on_right_press(Message::OpenIslandMenu)
    .into()
}

/// Right-click quick menu: Play/Pause while a player exists, then Mute.
pub fn quick_menu(app: &App) -> MenuState {
    let mut entries = Vec::new();
    if let Some(label) = play_label(app) {
        entries.push(MenuEntry::row(
            label,
            Some(Message::MusicAction(mpris::Command::PlayPause)),
        ));
    }
    if let ServiceState::Ready(audio) = &app.audio {
        if !entries.is_empty() {
            entries.push(MenuEntry::separator());
        }
        entries.push(MenuEntry::row(
            if audio.muted { "Unmute" } else { "Mute" },
            Some(Message::MuteToggle),
        ));
    }

    MenuState {
        open: true,
        kind: MenuKind::Island,
        header: None,
        icon: None,
        entries,
        slider: None,
    }
}

/// Play/Pause entry label for the open player; `None` without a player.
pub fn play_label(app: &App) -> Option<&'static str> {
    match &app.music {
        ServiceState::Ready(player) => Some(if player.status == Playback::Playing {
            "Pause"
        } else {
            "Play"
        }),
        ServiceState::Unavailable(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::services::weather::Weather;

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
}
