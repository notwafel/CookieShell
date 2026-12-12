//! Audio state and debounce tests.

use super::*;

#[test]
fn volume_step_is_debounced_and_clamped() {
    let mut app = App::new(Config::default());
    app.audio = ServiceState::Ready(crate::services::audio::AudioState {
        volume: 98,
        muted: false,
        mic_volume: 0,
        mic_muted: false,
        mic_available: false,
    });

    let _ = app.update(Message::VolumeStep(1));
    assert_eq!(volume(&app), Some(100));

    // Force the window instead of relying on two updates landing inside 40 ms.
    app.last_volume_step = Some(Instant::now());
    let _ = app.update(Message::VolumeStep(-1));
    assert_eq!(volume(&app), Some(100));
    assert_eq!(app.pending_volume_steps, -1);
}

#[test]
fn mute_toggles_the_audio_state_without_spawning() {
    let mut app = App::new(Config::default());
    app.audio = ServiceState::Ready(crate::services::audio::AudioState {
        volume: 50,
        muted: false,
        mic_volume: 10,
        mic_muted: false,
        mic_available: false,
    });
    let _ = app.update(Message::MuteToggle);
    let ServiceState::Ready(audio) = app.audio else {
        panic!("audio stays ready");
    };
    assert!(audio.muted);
    assert_eq!(audio.volume, 50);
}
