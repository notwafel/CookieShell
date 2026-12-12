//! Audio state, wheel steps, slider commits and mute toggles.

use std::time::Instant;

use iced::Task;

use crate::app::{App, Message, surfaces};
use crate::services::ServiceState;
use crate::services::audio::{self, AudioState};
use crate::surfaces::menu::MenuKind;
use crate::views;
use crate::views::right::status;

/// Latest audio poll; a failure keeps the last good reading.
///
/// The stream already re-sends the last `Ready` state on a transient error, so
/// this handler only stores an `Unavailable` reason before the first reading.
pub fn audio(app: &mut App, state: ServiceState<AudioState>) -> Task<Message> {
    match state {
        ServiceState::Ready(audio) => {
            app.audio = ServiceState::Ready(audio);
            refresh_audio_menu(app)
        }
        ServiceState::Unavailable(reason) => {
            if !matches!(app.audio, ServiceState::Ready(_)) {
                app.audio = ServiceState::Unavailable(reason);
            }
            Task::none()
        }
    }
}

/// A volume or mute command finished; only failures matter.
pub fn audio_command(_app: &mut App, result: Result<(), String>) -> Task<Message> {
    if let Err(error) = result {
        tracing::warn!(%error, "audio command failed");
    }
    Task::none()
}

/// One wheel notch: applied now, or coalesced into the next tick.
pub fn volume_step(app: &mut App, direction: i8) -> Task<Message> {
    if direction == 0 {
        return Task::none();
    }
    let now = Instant::now();
    if !audio::step_allowed(app.last_volume_step, now) {
        app.pending_volume_steps = app
            .pending_volume_steps
            .saturating_add(i16::from(direction));
        return Task::none();
    }
    // Record the step even when it clamps, so a reversal is throttled too.
    app.last_volume_step = Some(now);
    let Some(current) = current_volume(app) else {
        return Task::none();
    };
    // Fold any steps still waiting for the tick into this immediate one, so
    // input order is preserved.
    let steps = app
        .pending_volume_steps
        .saturating_add(i16::from(direction));
    app.pending_volume_steps = 0;
    let delta = steps.saturating_mul(i16::from(app.cfg.modules.audio.step));
    let next = audio::step_volume_amount(current, delta);
    if next == current {
        return Task::none();
    }
    apply_volume(app, next)
}

/// Apply wheel steps that arrived inside the previous debounce window.
pub fn flush_volume_step(app: &mut App) -> Task<Message> {
    let pending = app.pending_volume_steps;
    if pending == 0 {
        return Task::none();
    }
    let now = Instant::now();
    if !audio::step_allowed(app.last_volume_step, now) {
        return Task::none();
    }
    // Clear before bailing: without a volume there is nothing to apply, and a
    // pending count would keep the 40 ms flush stream alive forever.
    app.pending_volume_steps = 0;
    let Some(current) = current_volume(app) else {
        return Task::none();
    };
    app.last_volume_step = Some(now);
    let delta = pending.saturating_mul(i16::from(app.cfg.modules.audio.step));
    let next = audio::step_volume_amount(current, delta);
    if next == current {
        return Task::none();
    }
    apply_volume(app, next)
}

/// Slider drag: preview only, so `wpctl` is not spammed.
pub fn volume_preview(app: &mut App, value: u8) -> Task<Message> {
    app.volume_preview = Some(audio::clamp_volume(value));
    Task::none()
}

/// Slider release: commit the previewed value.
pub fn volume_set(app: &mut App, value: u8) -> Task<Message> {
    app.volume_preview = None;
    apply_volume(app, audio::clamp_volume(value))
}

/// Optimistically show `value` before `wpctl` answers; a failed command keeps
/// it until the next poll corrects the state.
fn apply_volume(app: &mut App, value: u8) -> Task<Message> {
    if let ServiceState::Ready(state) = app.audio {
        app.audio = ServiceState::Ready(AudioState {
            volume: value,
            ..state
        });
    }
    let menu = refresh_audio_menu(app);
    let command = Task::perform(
        async move {
            audio::set_volume(value)
                .await
                .map_err(|error| error.to_string())
        },
        Message::AudioCommand,
    );
    Task::batch([menu, command])
}

/// Toggle the sink mute and refresh an open volume or island menu.
pub fn mute(app: &mut App) -> Task<Message> {
    let ServiceState::Ready(state) = app.audio else {
        return Task::none();
    };
    let muted = !state.muted;
    app.audio = ServiceState::Ready(AudioState { muted, ..state });
    let menu = refresh_audio_menu(app);
    let command = Task::perform(
        async move {
            audio::set_muted(muted)
                .await
                .map_err(|error| error.to_string())
        },
        Message::AudioCommand,
    );
    Task::batch([menu, command])
}

/// Toggle the source mute and refresh an open volume menu.
pub fn mic_mute(app: &mut App) -> Task<Message> {
    let ServiceState::Ready(state) = app.audio else {
        return Task::none();
    };
    if !state.mic_available {
        return Task::none();
    }
    let muted = !state.mic_muted;
    app.audio = ServiceState::Ready(AudioState {
        mic_muted: muted,
        ..state
    });
    let menu = refresh_audio_menu(app);
    let command = Task::perform(
        async move {
            audio::set_mic_muted(muted)
                .await
                .map_err(|error| error.to_string())
        },
        Message::AudioCommand,
    );
    Task::batch([menu, command])
}

/// Rebuild the open audio menu so labels and height follow the latest state.
fn refresh_audio_menu(app: &mut App) -> Task<Message> {
    if !app.menu.open {
        return Task::none();
    }
    match app.menu.kind {
        MenuKind::Volume => {
            app.menu = status::menu(app);
            surfaces::resize_menu(app)
        }
        MenuKind::Island => {
            app.menu = views::island::quick_menu(app);
            Task::none()
        }
        MenuKind::Power => Task::none(),
        MenuKind::Tray | MenuKind::TrayList => Task::none(),
    }
}

fn current_volume(app: &App) -> Option<u8> {
    match &app.audio {
        ServiceState::Ready(audio) => Some(audio.volume),
        ServiceState::Unavailable(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::services::audio::AudioState;
    use std::time::{Duration, Instant};

    fn ready(volume: u8) -> ServiceState<AudioState> {
        ServiceState::Ready(AudioState {
            volume,
            muted: false,
            mic_volume: 0,
            mic_muted: false,
            mic_available: false,
        })
    }

    #[test]
    fn a_burst_of_steps_coalesces_into_one_trailing_apply() {
        let mut app = App::new(Config::default());
        app.audio = ready(50);

        let _ = volume_step(&mut app, 1);
        assert_eq!(current_volume(&app), Some(55));

        // Force every following notch inside the debounce window.
        for _ in 0..4 {
            app.last_volume_step = Some(Instant::now());
            let _ = volume_step(&mut app, 1);
        }
        assert_eq!(current_volume(&app), Some(55));
        assert_eq!(app.pending_volume_steps, 4);

        app.last_volume_step = Instant::now().checked_sub(Duration::from_millis(40));
        let _ = flush_volume_step(&mut app);
        assert_eq!(current_volume(&app), Some(75));
        assert_eq!(app.pending_volume_steps, 0);
    }

    #[test]
    fn a_volume_flush_applies_the_trailing_steps_once() {
        let mut app = App::new(Config::default());
        app.audio = ready(50);

        let _ = volume_step(&mut app, 1);
        for _ in 0..2 {
            app.last_volume_step = Some(Instant::now());
            let _ = volume_step(&mut app, 1);
        }
        assert_eq!(current_volume(&app), Some(55));
        assert_eq!(app.pending_volume_steps, 2);

        app.last_volume_step = Instant::now().checked_sub(Duration::from_millis(40));
        let _ = app.update(Message::VolumeFlush);
        assert_eq!(current_volume(&app), Some(65));
        assert_eq!(app.pending_volume_steps, 0);

        // Nothing left: a second flush must not move the volume again.
        let _ = app.update(Message::VolumeFlush);
        assert_eq!(current_volume(&app), Some(65));
        assert_eq!(app.pending_volume_steps, 0);
    }

    #[test]
    fn a_clamped_step_still_starts_the_debounce() {
        let mut app = App::new(Config::default());
        app.audio = ready(100);

        let _ = volume_step(&mut app, 1);
        assert!(app.last_volume_step.is_some());
        assert_eq!(current_volume(&app), Some(100));
    }

    #[test]
    fn an_allowed_step_folds_in_the_pending_steps() {
        let mut app = App::new(Config::default());
        app.audio = ready(50);

        let _ = volume_step(&mut app, 1);
        app.last_volume_step = Some(Instant::now());
        let _ = volume_step(&mut app, 1);
        assert_eq!(app.pending_volume_steps, 1);

        app.last_volume_step = Instant::now().checked_sub(Duration::from_millis(40));
        let _ = volume_step(&mut app, -1);
        assert_eq!(current_volume(&app), Some(55));
        assert_eq!(app.pending_volume_steps, 0);
    }
}
