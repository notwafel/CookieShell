//! driftwm feed and config reload handlers.

use std::time::Instant;

use iced::Task;

use crate::app::{App, Message, Role};
use crate::config::Config;
use crate::ipc::proto::StateSnapshot;
use crate::model::desktops::DesktopSet;
use crate::model::feed::FeedState;
use crate::theme::Theme;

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
        if let Some(id) = app.registry.get(Role::Bar) {
            app.registry.set(Role::Bar, None);
            return Task::done(Message::RemoveWindow(id));
        }
    }
    Task::none()
}

pub fn driftwm_offline(app: &mut App) -> Task<Message> {
    app.feed = FeedState::Offline;
    app.last_camera_change = Some(Instant::now());
    app.snap_sent = false;
    Task::none()
}

pub fn config_reloaded(app: &mut App, cfg: Config) -> Task<Message> {
    let snapshot = app.feed.snapshot().cloned().unwrap_or_default();
    app.theme = Theme::from_config(&cfg);
    app.desktop_set = DesktopSet::from_config(&cfg.desktops).with_output(&cfg.bar.output);
    app.desktop_state = app.desktop_set.views(&snapshot, app.desktop_state.active);
    app.last_camera_change = Some(Instant::now());
    app.last_camera = None;
    app.snap_sent = false;
    app.cfg = cfg;
    Task::none()
}
