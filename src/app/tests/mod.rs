//! Application state tests.

pub(crate) use super::*;
pub(crate) use crate::config::DesktopItem;
pub(crate) use crate::ipc::proto::{OutputInfo, ScreenWindow, StateSnapshot};
pub(crate) use iced_exwlshell::shell::ShellInfo;
pub(crate) use std::time::{Duration, Instant};

mod appearance;
mod desktop;
mod menus;
mod panel;
mod services;
mod surfaces;

fn shell(id: Id) -> ShellInfo {
    ShellInfo {
        window: id,
        shell: ShellType::LayerShell,
    }
}

fn volume(app: &App) -> Option<u8> {
    match &app.audio {
        ServiceState::Ready(audio) => Some(audio.volume),
        ServiceState::Unavailable(_) => None,
    }
}
