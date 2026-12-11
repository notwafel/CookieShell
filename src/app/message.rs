//! Application messages shared by every surface and service.

use iced::window::Id;
use iced_exwlshell::shell::ShellInfo;

use crate::config::Config;
use crate::ipc::proto::StateSnapshot;
use crate::ipc::server::Request;
use crate::services::ServiceState;
use crate::services::sysinfo::Snapshot;
use crate::services::weather::Weather;
use crate::tabs::Tab;
use crate::tabs::system::Action;

/// Every later task adds its own variants here; no task edits another's.
#[iced_exwlshell::to_exwlshell_message]
#[derive(Debug, Clone)]
pub enum Message {
    ShellAppeared(ShellInfo),
    ShellClosed(Id),
    Driftwm(StateSnapshot),
    DriftwmOffline,
    Tick,
    /// 16 ms frame while the island width is animating.
    AnimationTick,
    Weather(Option<Weather>),
    Sys(ServiceState<Snapshot>),
    SystemShortcut(Action),
    /// Fresh uptime seconds while the About tab is open; `None` when unreadable.
    HostUptime(Option<u64>),
    /// `checkupdates` count; `None` when unavailable.
    HostUpdates(Option<u32>),
    /// Open the configured terminal on the system update.
    AboutUpdate,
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
