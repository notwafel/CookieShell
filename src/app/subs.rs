//! Subscriptions: driftwm feed, our own IPC socket, clock tick, weather,
//! island animation frames and events.

use std::time::Duration;

use iced::Subscription;

use crate::ipc;
use crate::services::{
    ServiceState, audio, battery, bluetooth, hostinfo, lyrics, mpris, network, sysinfo, tray,
    weather,
};
use crate::surfaces::menu::MenuKind;
use crate::tabs::{Tab, lyrics_mode};

use super::{App, Message};

impl App {
    pub fn subscription(&self) -> Subscription<Message> {
        let weather = if self.cfg.island.show_weather {
            weather::subscription(
                self.cfg.modules.weather.latitude,
                self.cfg.modules.weather.longitude,
                &self.cfg.modules.weather.units,
            )
        } else {
            Subscription::none()
        };
        Subscription::batch([
            ipc::subscribe::subscription(),
            ipc::server::subscription(),
            crate::config::watch::subscription(crate::config::path()),
            iced::time::every(Duration::from_secs(1)).map(|_| Message::Tick),
            animation(self.island.settled(), self.lyrics.settled()),
            weather,
            system_poll(self.panel.open, self.panel.tab),
            host_poll(self.panel.open, self.panel.tab),
            audio_poll(
                self.cfg.bar.hide_on_fullscreen && self.feed.fullscreen().is_some(),
                self.menu.open && self.menu.kind == MenuKind::Volume,
            ),
            network::subscription(),
            bluetooth::subscription(),
            battery::subscription(),
            tray::subscription(tray::TrayMode::parse(&self.cfg.modules.tray.mode)),
            music_poll(
                self.panel.open,
                self.panel.tab,
                self.menu.open && self.menu.kind == MenuKind::Island,
            ),
            music_tick(music_playing(self), music_visible(self)),
            lyrics::subscription(lyrics_request(self)),
            volume_flush(self.pending_volume_steps != 0),
            hostinfo::updates_subscription(),
            iced::event::listen_with(keyboard_event),
            iced::window::close_events().map(Message::ShellClosed),
        ])
    }
}

/// sysinfo polls only while the System tab is the open one.
fn system_poll(open: bool, tab: Tab) -> Subscription<Message> {
    if open && tab == Tab::System {
        sysinfo::subscription()
    } else {
        Subscription::none()
    }
}

/// Uptime refreshes only while the About tab is the open one.
fn host_poll(open: bool, tab: Tab) -> Subscription<Message> {
    if open && tab == Tab::About {
        hostinfo::uptime_subscription()
    } else {
        Subscription::none()
    }
}

/// Audio polls unless the bar is hidden for a fullscreen window.
///
/// The source is only read while the volume menu is open; the subscription key
/// changes then, so the source is fetched immediately.
fn audio_poll(bar_hidden: bool, volume_menu_open: bool) -> Subscription<Message> {
    if bar_hidden {
        Subscription::none()
    } else {
        audio::subscription(volume_menu_open)
    }
}

/// MPRIS polls only while the Music tab or the island menu is visible.
fn music_poll(open: bool, tab: Tab, island_menu: bool) -> Subscription<Message> {
    let music_tab = open && tab == Tab::Music;
    if music_tab || island_menu {
        mpris::subscription((music_tab, island_menu))
    } else {
        Subscription::none()
    }
}

/// 250 ms frames advance the stored position only while playing and visible.
fn music_tick(playing: bool, visible: bool) -> Subscription<Message> {
    if playing && visible {
        iced::time::every(Duration::from_millis(250)).map(|_| Message::MusicTick)
    } else {
        Subscription::none()
    }
}

fn music_playing(app: &App) -> bool {
    matches!(&app.music, crate::services::ServiceState::Ready(player) if player.status.is_playing())
}

fn music_visible(app: &App) -> bool {
    (app.panel.open && app.panel.tab == Tab::Music)
        || (app.menu.open && app.menu.kind == MenuKind::Island)
}

/// Lyrics are fetched only while the Music tab shows them, the module is on
/// and a track exists.
fn lyrics_request(app: &App) -> Option<lyrics::Request> {
    if !(app.panel.open && lyrics_mode(app)) || !app.cfg.modules.music.lyrics {
        return None;
    }
    let ServiceState::Ready(player) = &app.music else {
        return None;
    };
    if player.title.trim().is_empty() {
        return None;
    }
    let request = lyrics::Request::for_player(player);
    // A finished fetch is not repeated when lyrics mode is hidden and shown
    // again; only a track change asks LRCLIB again.
    if app.lyrics.attempted() && app.lyrics.track.as_deref() == Some(request.key().as_str()) {
        return None;
    }
    Some(request)
}

/// 16 ms frames only while the island width or the lyrics spring is moving.
fn animation(island_settled: bool, lyrics_settled: bool) -> Subscription<Message> {
    if island_settled && lyrics_settled {
        Subscription::none()
    } else {
        iced::time::every(Duration::from_millis(16)).map(|_| Message::AnimationTick)
    }
}

/// Debounce frames only while wheel steps are waiting to be applied.
fn volume_flush(pending: bool) -> Subscription<Message> {
    if pending {
        iced::time::every(audio::STEP_DEBOUNCE).map(|_| Message::VolumeFlush)
    } else {
        Subscription::none()
    }
}

fn keyboard_event(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<Message> {
    if matches!(&event, iced::Event::Keyboard(_)) {
        Some(Message::Event(event))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animation_subscribes_only_while_moving() {
        assert_eq!(animation(true, true).units(), 0);
        assert_eq!(animation(false, true).units(), 1);
        assert_eq!(animation(true, false).units(), 1);
        assert_eq!(animation(false, false).units(), 1);
    }

    #[test]
    fn sysinfo_polls_only_on_the_open_system_tab() {
        assert_eq!(system_poll(false, Tab::System).units(), 0);
        assert_eq!(system_poll(true, Tab::Today).units(), 0);
        assert_eq!(system_poll(true, Tab::System).units(), 1);
    }

    #[test]
    fn uptime_polls_only_on_the_open_about_tab() {
        assert_eq!(host_poll(false, Tab::About).units(), 0);
        assert_eq!(host_poll(true, Tab::Today).units(), 0);
        assert_eq!(host_poll(true, Tab::About).units(), 1);
    }

    #[test]
    fn audio_polls_unless_the_bar_is_hidden() {
        assert_eq!(audio_poll(false, false).units(), 1);
        assert_eq!(audio_poll(false, true).units(), 1);
        assert_eq!(audio_poll(true, false).units(), 0);
        assert_eq!(audio_poll(true, true).units(), 0);
    }

    #[test]
    fn volume_flush_subscribes_only_while_steps_are_pending() {
        assert_eq!(volume_flush(false).units(), 0);
        assert_eq!(volume_flush(true).units(), 1);
    }

    #[test]
    fn music_polls_only_on_the_music_tab_or_island_menu() {
        assert_eq!(music_poll(false, Tab::Music, false).units(), 0);
        assert_eq!(music_poll(true, Tab::Today, false).units(), 0);
        assert_eq!(music_poll(true, Tab::Music, false).units(), 1);
        assert_eq!(music_poll(false, Tab::Today, true).units(), 1);
    }

    #[test]
    fn music_ticks_only_while_playing_and_visible() {
        assert_eq!(music_tick(false, true).units(), 0);
        assert_eq!(music_tick(true, false).units(), 0);
        assert_eq!(music_tick(true, true).units(), 1);
    }

    #[test]
    fn lyrics_fetch_only_while_visible_with_a_track() {
        let mut app = App::new(crate::config::Config::default());
        assert!(lyrics_request(&app).is_none());

        app.panel.open_tab(Tab::Music);
        app.panel.lyrics = true;
        assert!(lyrics_request(&app).is_none(), "no player");

        app.music = ServiceState::Ready(crate::services::mpris::PlayerState {
            status: crate::services::mpris::Playback::Playing,
            title: "Song".to_owned(),
            artist: "Band".to_owned(),
            album: "Record".to_owned(),
            art_url: None,
            art: None,
            position_ms: 0,
            length_ms: Some(185_000),
            can_go_next: true,
            can_go_previous: true,
        });
        let request = lyrics_request(&app).expect("visible track");
        assert_eq!(request.title, "Song");
        assert_eq!(request.length_ms, 185_000);

        app.panel.lyrics = false;
        assert!(lyrics_request(&app).is_none());
    }

    #[test]
    fn lyrics_are_not_refetched_after_a_result() {
        let mut app = App::new(crate::config::Config::default());
        app.panel.open_tab(Tab::Music);
        app.panel.lyrics = true;
        app.music = ServiceState::Ready(crate::services::mpris::PlayerState {
            status: crate::services::mpris::Playback::Playing,
            title: "Song".to_owned(),
            artist: "Band".to_owned(),
            album: "Record".to_owned(),
            art_url: None,
            art: None,
            position_ms: 0,
            length_ms: Some(185_000),
            can_go_next: true,
            can_go_previous: true,
        });
        let request = lyrics_request(&app).expect("visible track");
        app.lyrics.begin(Some(request.key()));
        app.lyrics
            .set_lines(crate::util::lrc::parse_lrc("[00:01.00]one"), 0, 0);
        assert!(lyrics_request(&app).is_none());
    }

    #[test]
    fn lyrics_fetch_honors_the_module_switch() {
        let mut app = App::new(crate::config::Config::default());
        app.panel.open_tab(Tab::Music);
        app.panel.lyrics = true;
        app.music = ServiceState::Ready(crate::services::mpris::PlayerState {
            status: crate::services::mpris::Playback::Playing,
            title: "Song".to_owned(),
            artist: "Band".to_owned(),
            album: "Record".to_owned(),
            art_url: None,
            art: None,
            position_ms: 0,
            length_ms: Some(185_000),
            can_go_next: true,
            can_go_previous: true,
        });
        app.cfg.modules.music.lyrics = false;
        assert!(lyrics_request(&app).is_none());
    }
}
