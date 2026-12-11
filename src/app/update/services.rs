//! driftwm feed and config reload handlers.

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
    Task::none()
}

pub fn config_reloaded(app: &mut App, cfg: Config) -> Task<Message> {
    let snapshot = app.feed.snapshot().cloned().unwrap_or_default();
    app.theme = Theme::from_config(&cfg);
    app.desktop_set = DesktopSet::from_config(&cfg.desktops).with_output(&cfg.bar.output);
    app.desktop_state = app.desktop_set.views(&snapshot, app.desktop_state.active);
    app.cfg = cfg;
    Task::none()
}
