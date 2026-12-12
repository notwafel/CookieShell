//! System tab: sysinfo snapshots and shortcut commands.

use iced::Task;

use crate::app::{App, Message};
use crate::services::ServiceState;
use crate::services::sysinfo::Snapshot;
use crate::tabs::system::Action;

/// Store the latest poll; the view renders `Unavailable` as `—`.
pub fn snapshot(app: &mut App, state: ServiceState<Snapshot>) -> Task<Message> {
    app.sys = state;
    Task::none()
}

/// Spawn a shortcut without waiting; failures are logged by `Action::spawn`.
pub fn shortcut(_app: &mut App, action: Action) -> Task<Message> {
    action.spawn();
    Task::none()
}
