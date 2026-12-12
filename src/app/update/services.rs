//! driftwm feed and own-IPC request handlers.

use std::time::Instant;

use iced::Task;

use crate::app::{App, Message, Role};
use crate::ipc::proto::StateSnapshot;
use crate::ipc::server::Request;
use crate::model::feed::FeedState;
use crate::services::ServiceState;
use crate::services::battery::BatteryState;
use crate::services::bluetooth::BtState;
use crate::services::network::WifiState;
use crate::services::weather::Weather;
use crate::tabs::Tab;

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

/// Latest WiFi reading from the network stream.
pub fn network(app: &mut App, state: ServiceState<WifiState>) -> Task<Message> {
    app.network = state;
    Task::none()
}

/// Latest BlueZ reading from the bluetooth stream.
pub fn bluetooth(app: &mut App, state: ServiceState<BtState>) -> Task<Message> {
    app.bluetooth = state;
    Task::none()
}

/// Latest battery reading from the 30 s poll.
pub fn battery(app: &mut App, state: ServiceState<BatteryState>) -> Task<Message> {
    app.battery = state;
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
        Request::Reload => match super::reload::load_config(&crate::config::path()) {
            Some(cfg) => Task::done(Message::ConfigReloaded(Box::new(cfg))),
            None => Task::none(),
        },
        Request::Quit => iced::exit(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Message;
    use crate::config::Config;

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
}
