//! driftwm feed, config reload and own-IPC request handlers.

use std::path::Path;
use std::time::Instant;

use iced::Task;

use crate::app::{App, Message, Role};
use crate::config::Config;
use crate::ipc::proto::StateSnapshot;
use crate::ipc::server::Request;
use crate::model::desktops::DesktopSet;
use crate::model::feed::FeedState;
use crate::services::ServiceState;
use crate::services::audio::{self, AudioState};
use crate::services::power::{self, Confirm};
use crate::services::weather::Weather;
use crate::surfaces::menu::MenuKind;
use crate::tabs::Tab;
use crate::theme::Theme;
use crate::views;
use crate::views::right::{power as power_view, status};

pub fn driftwm(app: &mut App, snapshot: StateSnapshot) -> Task<Message> {
    if app.feed.snapshot() == Some(&snapshot) {
        return Task::none();
    }
    let camera = app.desktop_set.camera(&snapshot);
    if camera != app.last_camera {
        app.last_camera = camera;
        app.last_camera_change = Some(Instant::now());
        app.snap_sent = false;
    }
    app.desktop_state = app.desktop_set.views(&snapshot, app.desktop_state.active);
    let fullscreen = snapshot.fullscreen.is_some();
    app.feed.ingest(snapshot);

    if app.cfg.bar.hide_on_fullscreen && fullscreen {
        let bar = match app.registry.get(Role::Bar) {
            Some(id) => {
                app.registry.set(Role::Bar, None);
                Task::done(Message::RemoveWindow(id))
            }
            None => Task::none(),
        };
        return Task::batch([bar, super::panel::panel_dismiss(app)]);
    }
    Task::none()
}

pub fn driftwm_offline(app: &mut App) -> Task<Message> {
    app.feed = FeedState::Offline;
    app.last_camera_change = Some(Instant::now());
    app.snap_sent = false;
    Task::none()
}

/// Latest weather fetch; `None` hides the label until the next success.
pub fn weather(app: &mut App, weather: Option<Weather>) -> Task<Message> {
    app.weather = weather;
    Task::none()
}

/// Latest audio poll; a failure keeps the last good reading.
pub fn audio(app: &mut App, state: ServiceState<AudioState>) -> Task<Message> {
    match state {
        ServiceState::Ready(audio) => {
            app.volume = Some(audio.volume);
            app.audio = ServiceState::Ready(audio);
            refresh_audio_menu(app);
        }
        ServiceState::Unavailable(reason) => {
            if !matches!(app.audio, ServiceState::Ready(_)) {
                app.audio = ServiceState::Unavailable(reason);
            }
        }
    }
    Task::none()
}

/// A volume or mute command finished; only failures matter.
pub fn audio_command(_app: &mut App, result: Result<(), String>) -> Task<Message> {
    if let Err(error) = result {
        tracing::warn!(%error, "audio command failed");
    }
    Task::none()
}

/// One wheel notch: debounced, clamped, then sent to `wpctl`.
pub fn volume_step(app: &mut App, direction: i8) -> Task<Message> {
    if direction == 0 {
        return Task::none();
    }
    let now = Instant::now();
    if !audio::step_allowed(app.last_volume_step, now) {
        return Task::none();
    }
    let Some(current) = app.volume else {
        return Task::none();
    };
    let next = audio::step_volume(current, direction, app.cfg.modules.audio.step);
    if next == current {
        return Task::none();
    }
    app.last_volume_step = Some(now);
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

fn apply_volume(app: &mut App, value: u8) -> Task<Message> {
    app.volume = Some(value);
    if let ServiceState::Ready(state) = app.audio {
        app.audio = ServiceState::Ready(AudioState {
            volume: value,
            ..state
        });
    }
    refresh_audio_menu(app);
    Task::perform(
        async move {
            audio::set_volume(value)
                .await
                .map_err(|error| error.to_string())
        },
        Message::AudioCommand,
    )
}

/// Toggle the sink mute and refresh an open volume or island menu.
pub fn mute(app: &mut App) -> Task<Message> {
    let ServiceState::Ready(state) = app.audio else {
        return Task::none();
    };
    let muted = !state.muted;
    app.audio = ServiceState::Ready(AudioState { muted, ..state });
    refresh_audio_menu(app);
    Task::perform(
        async move {
            audio::set_muted(muted)
                .await
                .map_err(|error| error.to_string())
        },
        Message::AudioCommand,
    )
}

/// Toggle the source mute and refresh an open volume menu.
pub fn mic_mute(app: &mut App) -> Task<Message> {
    let ServiceState::Ready(state) = app.audio else {
        return Task::none();
    };
    let muted = !state.mic_muted;
    app.audio = ServiceState::Ready(AudioState {
        mic_muted: muted,
        ..state
    });
    refresh_audio_menu(app);
    Task::perform(
        async move {
            audio::set_mic_muted(muted)
                .await
                .map_err(|error| error.to_string())
        },
        Message::AudioCommand,
    )
}

/// Rebuild the open audio menu so labels follow the latest state.
fn refresh_audio_menu(app: &mut App) {
    if !app.menu.open {
        return;
    }
    match app.menu.kind {
        MenuKind::Volume => app.menu = status::menu(app),
        MenuKind::Island => app.menu = views::island::quick_menu(app),
        MenuKind::Power => {}
    }
}

/// One power entry click; the second click inside the window runs it.
pub fn power(app: &mut App, action: power::Action) -> Task<Message> {
    let (decision, pending) = power::confirm_action(
        app.pending_confirm,
        action,
        Instant::now(),
        &app.cfg.modules.power.confirm,
    );
    app.pending_confirm = pending;

    match decision {
        Confirm::Run => {
            if let Err(error) = action.run() {
                tracing::warn!(%error, ?action, "power action failed");
            }
            super::panel::panel_dismiss(app)
        }
        Confirm::Arm => {
            if app.menu.open && app.menu.kind == MenuKind::Power {
                app.menu = power_view::menu(app);
            }
            Task::none()
        }
    }
}

/// Drop an armed confirmation that outlived the window; `true` when it did.
pub fn expire_confirm(app: &mut App) -> bool {
    if !power::expired(app.pending_confirm, Instant::now()) {
        return false;
    }
    app.pending_confirm = None;
    if app.menu.open && app.menu.kind == MenuKind::Power {
        app.menu = power_view::menu(app);
    }
    true
}

pub fn config_reloaded(app: &mut App, cfg: Config) -> Task<Message> {
    let snapshot = app.feed.snapshot().cloned().unwrap_or_default();
    let weather_changed = app.cfg.modules.weather.latitude != cfg.modules.weather.latitude
        || app.cfg.modules.weather.longitude != cfg.modules.weather.longitude
        || app.cfg.modules.weather.units != cfg.modules.weather.units
        || app.cfg.island.show_weather != cfg.island.show_weather;
    app.theme = Theme::from_config(&cfg);
    // A changed request restarts the weather stream; drop the old reading so
    // the label does not mix units or coordinates while the new fetch runs.
    // An unrelated reload keeps the reading and the stream alive.
    if weather_changed {
        app.weather = None;
    }
    app.desktop_set = DesktopSet::from_config(&cfg.desktops).with_output(&cfg.bar.output);
    app.desktop_state = app.desktop_set.views(&snapshot, app.desktop_state.active);
    app.last_camera_change = Some(Instant::now());
    app.last_camera = None;
    app.snap_sent = false;
    app.cfg = cfg;
    Task::none()
}

/// Handle one control request from `cookieshell msg`.
pub fn ipc(app: &mut App, request: Request) -> Task<Message> {
    match request {
        Request::Desktop(spec) => {
            match app
                .desktop_set
                .resolve_target(&spec, app.desktop_state.active)
            {
                Some(index) => crate::app::desktop_actions::switch_task(&app.desktop_set, index),
                None => {
                    tracing::warn!(%spec, "IPC: unknown desktop");
                    Task::none()
                }
            }
        }
        Request::ToggleIsland(Some(name)) => match Tab::from_name(&name) {
            Some(tab) => super::panel::island_tab(app, tab),
            None if name.eq_ignore_ascii_case("lyrics") => {
                app.panel.lyrics = true;
                super::panel::island_tab(app, Tab::Music)
            }
            None => {
                tracing::warn!(%name, "IPC: unknown island tab");
                Task::none()
            }
        },
        Request::ToggleIsland(None) => super::panel::island_toggle(app),
        Request::Reload => match reload_config(&crate::config::path()) {
            Some(cfg) => Task::done(Message::ConfigReloaded(Box::new(cfg))),
            None => Task::none(),
        },
        Request::Quit => iced::exit(),
    }
}

/// Load a config for `msg reload`; `None` keeps the running config.
fn reload_config(path: &Path) -> Option<Config> {
    match crate::config::load(path) {
        Ok((cfg, warnings)) => {
            for warning in warnings {
                tracing::warn!("{warning}");
            }
            Some(cfg)
        }
        Err(error) => {
            tracing::warn!("{error}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Message;

    #[test]
    fn ipc_toggle_island_opens_named_tab() {
        let mut app = App::new(Config::default());
        let _ = app.update(Message::Ipc(Request::ToggleIsland(Some("system".into()))));
        assert!(app.panel.open);
        assert_eq!(app.panel.tab, Tab::System);
    }

    #[test]
    fn ipc_toggle_island_none_toggles() {
        let mut app = App::new(Config::default());
        let _ = app.update(Message::Ipc(Request::ToggleIsland(None)));
        assert!(app.panel.open);
        let _ = app.update(Message::Ipc(Request::ToggleIsland(None)));
        assert!(!app.panel.open);
    }

    #[test]
    fn ipc_toggle_island_lyrics_opens_music_in_lyrics_mode() {
        let mut app = App::new(Config::default());
        let _ = app.update(Message::Ipc(Request::ToggleIsland(Some("lyrics".into()))));
        assert!(app.panel.open);
        assert_eq!(app.panel.tab, Tab::Music);
        assert!(app.panel.lyrics);
    }

    #[test]
    fn ipc_unknown_tab_is_ignored() {
        let mut app = App::new(Config::default());
        let _ = app.update(Message::Ipc(Request::ToggleIsland(Some("wat".into()))));
        assert!(!app.panel.open);
    }

    #[test]
    fn reload_config_accepts_a_good_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "[bar]\nheight = 44\n").unwrap();
        let cfg = reload_config(&path).unwrap();
        assert_eq!(cfg.bar.height, 44);
    }

    #[test]
    fn reload_config_keeps_running_config_on_bad_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "[bar\n").unwrap();
        assert!(reload_config(&path).is_none());
    }

    #[test]
    fn reload_config_keeps_running_config_on_missing_file() {
        let dir = tempfile::tempdir().unwrap();
        assert!(reload_config(&dir.path().join("absent.toml")).is_none());
    }

    fn weather() -> Weather {
        Weather {
            temp_c: 5.0,
            code: 0,
            label: "Clear".to_owned(),
        }
    }

    #[test]
    fn unrelated_reload_keeps_weather() {
        let mut app = App::new(Config::default());
        app.weather = Some(weather());
        let mut cfg = app.cfg.clone();
        cfg.bar.foreground = "#ffffff".to_owned();
        let _ = app.update(Message::ConfigReloaded(Box::new(cfg)));
        assert_eq!(app.weather, Some(weather()));
    }

    #[test]
    fn weather_config_change_clears_weather() {
        let mut app = App::new(Config::default());
        app.weather = Some(weather());
        let mut cfg = app.cfg.clone();
        cfg.modules.weather.units = "imperial".to_owned();
        let _ = app.update(Message::ConfigReloaded(Box::new(cfg)));
        assert!(app.weather.is_none());
    }
}
