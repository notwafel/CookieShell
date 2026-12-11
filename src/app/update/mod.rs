//! Routes messages to the update module that owns them.

mod about;
mod core;
mod desktop;
mod panel;
mod services;
mod system;

use iced::Task;

use super::{App, Message};

pub fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::ShellAppeared(info) => core::shell_appeared(app, info),
        Message::ShellClosed(id) => core::shell_closed(app, id),
        Message::Tick => Task::batch([core::tick(app), desktop::tick(app)]),
        Message::AnimationTick => core::animation_tick(app),
        Message::Weather(weather) => services::weather(app, weather),
        Message::Sys(state) => system::snapshot(app, state),
        Message::SystemShortcut(action) => system::shortcut(app, action),
        Message::HostUptime(secs) => about::uptime(app, secs),
        Message::HostUpdates(count) => about::updates(app, count),
        Message::AboutUpdate => about::update(app),
        Message::Event(event) => core::event(app, event),
        Message::Escape => core::escape(app),
        Message::Driftwm(snapshot) => services::driftwm(app, snapshot),
        Message::DriftwmOffline => services::driftwm_offline(app),
        Message::ConfigReloaded(cfg) => services::config_reloaded(app, *cfg),
        Message::Ipc(request) => services::ipc(app, request),
        Message::DesktopPressed(index) => desktop::pressed(app, index),
        Message::IslandToggle => panel::island_toggle(app),
        Message::IslandTab(tab) => panel::island_tab(app, tab),
        Message::LyricsToggle => panel::lyrics_toggle(app),
        Message::PanelDismiss => panel::panel_dismiss(app),
        Message::MenuDismiss => panel::menu_dismiss(app),
        other => {
            tracing::warn!("unrouted message: {other:?}");
            Task::none()
        }
    }
}
