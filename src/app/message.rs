//! Application messages shared by every surface and service.

use iced::window::Id;
use iced_exwlshell::shell::ShellInfo;

use crate::config::Config;
use crate::ipc::proto::StateSnapshot;
use crate::ipc::server::Request;
use crate::tabs::Tab;

/// Every later task adds its own variants here; no task edits another's.
#[iced_exwlshell::to_exwlshell_message]
#[derive(Debug, Clone)]
pub enum Message {
    ShellAppeared(ShellInfo),
    ShellClosed(Id),
    Driftwm(StateSnapshot),
    DriftwmOffline,
    Tick,
    Event(iced::Event),
    Escape,
    DesktopPressed(usize),
    IslandToggle,
    IslandTab(Tab),
    LyricsToggle,
    PanelDismiss,
    MenuDismiss,
    ConfigReloaded(Box<Config>),
    Ipc(Request),
}
