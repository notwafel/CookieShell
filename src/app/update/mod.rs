//! Routes messages to the update module that owns them.

mod about;
mod audio;
mod core;
mod desktop;
mod lyrics;
mod music;
mod panel;
mod power;
mod reload;
mod services;
mod system;
mod tray;

use iced::Task;

use super::{App, Message};

pub fn update(app: &mut App, message: Message) -> Task<Message> {
    // Explicit user intent cancels an armed power action; periodic polls and
    // command results must not, or the three-second window would never survive.
    // `PowerAction` is user input too, but its own handler advances the state
    // machine and must see the pending action first.
    if message.is_user_input() && !matches!(message, Message::PowerAction(_)) {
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
        Message::ConfigReloaded(cfg) => reload::config_reloaded(app, *cfg),
        Message::Ipc(request) => services::ipc(app, request),
        Message::DesktopPressed(index) => desktop::pressed(app, index),
        Message::IslandToggle => panel::island_toggle(app),
        Message::IslandTab(tab) => panel::island_tab(app, tab),
        Message::LyricsToggle => panel::lyrics_toggle(app),
        Message::PanelDismiss => panel::panel_dismiss(app),
        Message::Audio(state) => audio::audio(app, state),
        Message::Network(state) => services::network(app, state),
        Message::Bluetooth(state) => services::bluetooth(app, state),
        Message::Battery(state) => services::battery(app, state),
        Message::AudioCommand(result) => audio::audio_command(app, result),
        Message::VolumeStep(direction) => audio::volume_step(app, direction),
        Message::VolumeFlush => audio::flush_volume_step(app),
        Message::VolumePreview(value) => audio::volume_preview(app, value),
        Message::VolumeSet(value) => audio::volume_set(app, value),
        Message::MuteToggle => audio::mute(app),
        Message::MicMuteToggle => audio::mic_mute(app),
        Message::Music(state) => music::state(app, state),
        Message::MusicTick => music::tick(app),
        Message::MusicAction(command) => music::action(app, command),
        Message::MusicSeekPreview(fraction) => music::seek_preview(app, fraction),
        Message::MusicSeek(fraction) => music::seek(app, fraction),
        Message::MusicArt { url, bytes } => music::art(app, url, bytes),
        Message::MusicCommand(result) => music::command(app, result),
        Message::Tray(state) => tray::state(app, state),
        Message::OpenTrayMenu(service) => tray::open(app, service),
        Message::OpenTrayList => tray::open_list(app),
        Message::TrayMenuOpened {
            service,
            path,
            rows,
        } => tray::opened(app, service, path, rows),
        Message::TrayMenuClick { service, path, id } => tray::click(app, service, path, id),
        Message::TrayMenuRefresh {
            service,
            path,
            rows,
        } => tray::refresh(app, service, path, rows),
        Message::Lyrics { key, result } => lyrics::state(app, key, result),
        Message::OpenPowerMenu => panel::open_power_menu(app),
        Message::OpenVolumeMenu => panel::open_volume_menu(app),
        Message::OpenIslandMenu => panel::open_island_menu(app),
        Message::PowerAction(action) => power::power(app, action),
        other => {
            tracing::warn!("unrouted message: {other:?}");
            Task::none()
        }
    }
}
