//! Music tab: MPRIS state, interpolation ticks, controls and seeks.

use std::time::Instant;

use iced::Task;
use iced::widget::image::Handle;

use crate::app::{App, Message, surfaces};
use crate::model::music::MusicClock;
use crate::services::ServiceState;
use crate::services::lyrics;
use crate::services::mpris::{self, Command, Playback, PlayerState};
use crate::surfaces::menu::MenuKind;
use crate::util::lrc::LrcLine;
use crate::views;

/// Store the latest reading and restart the interpolation clock.
pub fn state(app: &mut App, mut state: ServiceState<PlayerState>) -> Task<Message> {
    let before = views::island::play_label(app);
    match &mut state {
        ServiceState::Ready(player) => {
            // Polls carry no artwork; keep the last loaded handle while the URL
            // is unchanged, even across a transient `Unavailable` reading.
            if player.art.is_none() {
                if let Some((url, handle)) = &app.music_art {
                    if player.art_url.as_deref() == Some(url.as_str()) {
                        player.art = Some(handle.clone());
                    }
                }
            }
            reset_clock(app, player.position_ms);
        }
        ServiceState::Unavailable(_) => app.music_clock = None,
    }
    app.music = state;
    sync_lyrics(app);
    refresh_island(app, before)
}

/// 250 ms tick: advance the stored position while playing.
pub fn tick(app: &mut App) -> Task<Message> {
    let offset = app.cfg.modules.music.lyrics_offset_ms;
    let ServiceState::Ready(player) = &mut app.music else {
        return Task::none();
    };
    if !player.status.is_playing() {
        return Task::none();
    }
    let Some(clock) = app.music_clock else {
        return Task::none();
    };
    let position = mpris::clamp_position(clock.position(true, Instant::now()), player.length_ms);
    player.position_ms = position;
    app.lyrics.advance(position, offset);
    Task::none()
}

/// A player control; Play/Pause flips the icon before the player answers.
pub fn action(app: &mut App, command: Command) -> Task<Message> {
    let before = views::island::play_label(app);
    if command == Command::PlayPause {
        if let ServiceState::Ready(player) = &mut app.music {
            player.status = if player.status.is_playing() {
                Playback::Paused
            } else {
                Playback::Playing
            };
            let position = player.position_ms;
            reset_clock(app, position);
        }
    }
    let refresh = refresh_island(app, before);
    Task::batch([refresh, run(command)])
}

/// Drag preview: move the knob without sending a command.
pub fn seek_preview(app: &mut App, fraction: f32) -> Task<Message> {
    app.music_seek_preview = fraction.is_finite().then(|| fraction.clamp(0.0, 1.0));
    Task::none()
}

/// Progress-bar release: seek forward to the clicked fraction.
pub fn seek(app: &mut App, fraction: f32) -> Task<Message> {
    app.music_seek_preview = None;
    let ServiceState::Ready(player) = &mut app.music else {
        return Task::none();
    };
    let Some(length) = player.length_ms else {
        return Task::none();
    };
    let Some((target, delta)) = seek_target(fraction, player.position_ms, length) else {
        return Task::none();
    };
    player.position_ms = target;
    reset_clock(app, target);
    app.lyrics
        .advance(target, app.cfg.modules.music.lyrics_offset_ms);
    run(Command::Seek(delta))
}

/// Artwork loaded out of band; ignore a load for a track that already changed.
pub fn art(app: &mut App, url: String, bytes: Option<Vec<u8>>) -> Task<Message> {
    let handle = bytes.map(Handle::from_bytes);
    app.music_art = handle.as_ref().map(|handle| (url.clone(), handle.clone()));
    if let ServiceState::Ready(player) = &mut app.music {
        if player.art_url.as_deref() == Some(url.as_str()) {
            player.art = handle;
        }
    }
    Task::none()
}

/// Player command result; only failures matter.
pub fn command(_app: &mut App, result: Result<(), String>) -> Task<Message> {
    if let Err(error) = result {
        tracing::warn!(%error, "player command failed");
    }
    Task::none()
}

/// Lyrics arrived out of band; a result for a track that already changed is
/// dropped.
pub fn lyrics(
    app: &mut App,
    key: String,
    result: Result<Vec<LrcLine>, lyrics::Error>,
) -> Task<Message> {
    if app.lyrics.track.as_deref() != Some(key.as_str()) {
        return Task::none();
    }
    let offset = app.cfg.modules.music.lyrics_offset_ms;
    let position = match &app.music {
        ServiceState::Ready(player) => player.position_ms,
        ServiceState::Unavailable(_) => 0,
    };
    match result {
        Ok(lines) if !lines.is_empty() => app.lyrics.set_lines(lines, position, offset),
        _ => app.lyrics.fail(),
    }
    Task::none()
}

/// Point the lyrics state at the current track and line.
fn sync_lyrics(app: &mut App) {
    let offset = app.cfg.modules.music.lyrics_offset_ms;
    match &app.music {
        ServiceState::Ready(player) => {
            app.lyrics
                .begin(Some(lyrics::Request::for_player(player).key()));
            app.lyrics.advance(player.position_ms, offset);
        }
        // A transient outage keeps the lines and the attempted marker, like the
        // artwork; the view shows `No track` while the player is gone.
        ServiceState::Unavailable(_) => {}
    }
}

fn reset_clock(app: &mut App, base_ms: u64) {
    let now = Instant::now();
    match &mut app.music_clock {
        Some(clock) => clock.reset(base_ms, now),
        None => app.music_clock = Some(MusicClock::new(base_ms, now)),
    }
}

/// Target position and relative delta for a seek; `None` when it cannot move.
fn seek_target(fraction: f32, position_ms: u64, length_ms: u64) -> Option<(u64, i64)> {
    let delta = mpris::seek_delta_us(fraction, position_ms, length_ms);
    if delta <= 0 {
        return None;
    }
    let target = position_ms
        .saturating_add(delta as u64 / 1000)
        .min(length_ms);
    Some((target, delta))
}

fn run(command: Command) -> Task<Message> {
    Task::perform(
        async move {
            mpris::command(command)
                .await
                .map_err(|error| error.to_string())
        },
        Message::MusicCommand,
    )
}

/// Rebuild an open island menu when its Play/Pause entry changes.
fn refresh_island(app: &mut App, before: Option<&'static str>) -> Task<Message> {
    if !(app.menu.open && app.menu.kind == MenuKind::Island) {
        return Task::none();
    }
    if views::island::play_label(app) == before {
        return Task::none();
    }
    let menu = views::island::quick_menu(app);
    // A player that died with no audio leaves nothing to show; an empty menu
    // surface would otherwise stay mapped.
    if menu.entries.is_empty() {
        return super::panel::panel_dismiss(app);
    }
    app.menu = menu;
    surfaces::resize_menu(app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seek_clamps_its_local_target_to_the_track_length() {
        assert_eq!(
            seek_target(0.5, 30_000, 120_000),
            Some((60_000, 30_000_000))
        );
        assert_eq!(seek_target(1.0, 119_500, 120_000), Some((120_000, 500_000)));
        assert_eq!(seek_target(0.1, 30_000, 120_000), None);
    }

    #[test]
    fn artwork_survives_a_transient_unavailable_poll() {
        fn player(art_url: Option<&str>) -> ServiceState<PlayerState> {
            ServiceState::Ready(PlayerState {
                status: Playback::Paused,
                title: "Song".to_owned(),
                artist: String::new(),
                album: String::new(),
                art_url: art_url.map(str::to_owned),
                art: None,
                position_ms: 0,
                length_ms: None,
                can_go_next: false,
                can_go_previous: false,
            })
        }

        let mut app = App::new(crate::config::Config::default());
        let url = "file:///tmp/a.png".to_owned();
        app.music = player(Some(&url));
        let _ = art(&mut app, url.clone(), Some(vec![1, 2, 3]));
        let _ = state(&mut app, ServiceState::Unavailable("bus went away"));
        let _ = state(&mut app, player(Some(&url)));
        let ServiceState::Ready(ready) = &app.music else {
            panic!("player is back");
        };
        assert!(ready.art.is_some());
    }

    #[test]
    fn stale_lyrics_for_an_old_track_are_ignored() {
        let mut app = App::new(crate::config::Config::default());
        app.lyrics.begin(Some("new".to_owned()));

        let _ = lyrics(
            &mut app,
            "old".to_owned(),
            Ok(crate::util::lrc::parse_lrc("[00:01.00]old")),
        );
        assert!(app.lyrics.lines.is_empty());

        let _ = lyrics(
            &mut app,
            "new".to_owned(),
            Ok(crate::util::lrc::parse_lrc("[00:01.00]new")),
        );
        assert_eq!(app.lyrics.lines.len(), 1);
        assert!(!app.lyrics.error);
    }

    #[test]
    fn a_failed_fetch_flags_the_empty_state() {
        let mut app = App::new(crate::config::Config::default());
        app.lyrics.begin(Some("track".to_owned()));
        let _ = lyrics(&mut app, "track".to_owned(), Err(lyrics::Error::NotFound));
        assert!(app.lyrics.error);
        assert!(app.lyrics.lines.is_empty());
    }

    #[test]
    fn lyrics_survive_a_transient_unavailable_poll() {
        fn player() -> ServiceState<PlayerState> {
            ServiceState::Ready(PlayerState {
                status: Playback::Playing,
                title: "Song".to_owned(),
                artist: "Band".to_owned(),
                album: String::new(),
                art_url: None,
                art: None,
                position_ms: 1_000,
                length_ms: Some(60_000),
                can_go_next: false,
                can_go_previous: false,
            })
        }

        let mut app = App::new(crate::config::Config::default());
        let _ = state(&mut app, player());
        app.lyrics
            .set_lines(crate::util::lrc::parse_lrc("[00:01.00]one"), 1_000, 0);

        let _ = state(&mut app, ServiceState::Unavailable("bus went away"));
        assert_eq!(app.lyrics.lines.len(), 1, "one outage keeps the lines");
        assert!(app.lyrics.attempted(), "and does not refetch");

        let _ = state(&mut app, player());
        assert_eq!(app.lyrics.lines.len(), 1, "same track keeps its lines");
    }
}
