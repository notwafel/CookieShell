//! Music tab: MPRIS state, interpolation ticks, controls and seeks.

use std::time::Instant;

use iced::Task;

use crate::app::{App, Message, surfaces};
use crate::services::ServiceState;
use crate::services::mpris::{self, Command, Playback, PlayerState};
use crate::surfaces::menu::MenuKind;
use crate::views;

/// Store the latest reading and restart the interpolation base.
pub fn state(app: &mut App, state: ServiceState<PlayerState>) -> Task<Message> {
    let before = views::island::play_label(app);
    match &state {
        ServiceState::Ready(player) => {
            app.music_position_base = player.position_ms;
            app.music_position_at = Some(Instant::now());
        }
        ServiceState::Unavailable(_) => app.music_position_at = None,
    }
    app.music = state;
    refresh_island(app, before)
}

/// 250 ms tick: advance the stored position while playing.
pub fn tick(app: &mut App) -> Task<Message> {
    let Some(base_at) = app.music_position_at else {
        return Task::none();
    };
    let ServiceState::Ready(player) = &mut app.music else {
        return Task::none();
    };
    if !player.status.is_playing() {
        return Task::none();
    }
    let position =
        mpris::interpolate_position(app.music_position_base, base_at, true, Instant::now());
    player.position_ms = mpris::clamp_position(position, player.length_ms);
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
            app.music_position_base = player.position_ms;
            app.music_position_at = Some(Instant::now());
        }
    }
    let refresh = refresh_island(app, before);
    Task::batch([refresh, run(command)])
}

/// Progress-bar release: seek forward to the clicked fraction.
pub fn seek(app: &mut App, fraction: f32) -> Task<Message> {
    let ServiceState::Ready(player) = &mut app.music else {
        return Task::none();
    };
    let Some(length) = player.length_ms else {
        return Task::none();
    };
    let delta = mpris::seek_delta_us(fraction, player.position_ms, length);
    if delta <= 0 {
        return Task::none();
    }
    let target = player
        .position_ms
        .saturating_add(delta as u64 / 1000)
        .min(length);
    player.position_ms = target;
    app.music_position_base = target;
    app.music_position_at = Some(Instant::now());
    run(Command::Seek(delta))
}

/// Player command result; only failures matter.
pub fn command(_app: &mut App, result: Result<(), String>) -> Task<Message> {
    if let Err(error) = result {
        tracing::warn!(%error, "player command failed");
    }
    Task::none()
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
    app.menu = views::island::quick_menu(app);
    surfaces::resize_menu(app)
}
