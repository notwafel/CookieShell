//! driftwm feed and config reload handlers.

use iced::Task;

use crate::app::{App, Message};
use crate::config::Config;
use crate::ipc::proto::StateSnapshot;
use crate::model::desktops::DesktopSet;
use crate::model::feed::FeedState;
use crate::theme::Theme;

pub fn driftwm(app: &mut App, snapshot: StateSnapshot) -> Task<Message> {
    if app.feed.ingest(snapshot.clone()) {
        app.desktop_state = app.desktop_set.views(&snapshot, app.desktop_state.active);
    }
    Task::none()
}

pub fn driftwm_offline(app: &mut App) -> Task<Message> {
    app.feed = FeedState::Offline;
    Task::none()
}

pub fn config_reloaded(app: &mut App, cfg: Config) -> Task<Message> {
    app.theme = Theme::from_config(&cfg);
    app.desktop_set = DesktopSet::from_config(&cfg.desktops).with_output(&cfg.bar.output);
    app.cfg = cfg;
    Task::none()
}
