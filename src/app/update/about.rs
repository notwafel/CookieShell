//! About tab: uptime refresh and the system update shortcut.

use iced::Task;

use crate::app::{App, Message};
use crate::util::spawn;

/// Store a fresh uptime; the view humanizes the seconds.
pub fn uptime(app: &mut App, secs: Option<u64>) -> Task<Message> {
    app.host.uptime_secs = secs;
    Task::none()
}

/// Store the latest `checkupdates` count; `None` renders as `—`.
pub fn updates(app: &mut App, count: Option<u32>) -> Task<Message> {
    app.host.updates = count;
    Task::none()
}

/// Open a terminal on the update; a missing terminal is only logged.
pub fn update(_app: &mut App) -> Task<Message> {
    if let Err(error) = spawn::spawn_terminal("sudo pacman -Syu") {
        tracing::warn!(%error, "cannot open a terminal for the system update");
    }
    Task::none()
}
