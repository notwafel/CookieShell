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
    // Any user intent cancels an armed power action; the one-second polls must
    // not, or the three-second confirmation window would never survive.
    let keeps_confirm = matches!(
        &message,
        Message::PowerAction(_)
            | Message::Tick
            | Message::AnimationTick
            | Message::Audio(_)
            | Message::Event(_)
    );
    if !keeps_confirm {
        app.pending_confirm = None;
    }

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
        Message::Audio(state) => services::audio(app, state),
        Message::AudioCommand(result) => services::audio_command(app, result),
        Message::VolumeStep(direction) => services::volume_step(app, direction),
        Message::VolumePreview(value) => services::volume_preview(app, value),
        Message::VolumeSet(value) => services::volume_set(app, value),
        Message::MuteToggle => services::mute(app),
        Message::MicMuteToggle => services::mic_mute(app),
        Message::OpenPowerMenu => panel::open_power_menu(app),
        Message::OpenVolumeMenu => panel::open_volume_menu(app),
        Message::OpenIslandMenu => panel::open_island_menu(app),
        Message::PowerAction(action) => services::power(app, action),
        other => {
            tracing::warn!("unrouted message: {other:?}");
            Task::none()
        }
    }
}
