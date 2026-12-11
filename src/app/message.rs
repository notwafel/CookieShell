//! Application messages shared by every surface and service.

use iced::window::Id;
use iced_exwlshell::shell::ShellInfo;

use crate::config::Config;
use crate::ipc::proto::StateSnapshot;
use crate::ipc::server::Request;
use crate::services::ServiceState;
use crate::services::audio::AudioState;
use crate::services::power;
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
    /// Default sink/source reading, or why `wpctl` did not answer.
    Audio(ServiceState<AudioState>),
    /// Result of a volume or mute command; only failures carry text.
    AudioCommand(Result<(), String>),
    /// One wheel notch on the volume icon.
    VolumeStep(i8),
    /// Slider value while dragging; not sent to `wpctl`.
    VolumePreview(u8),
    /// Slider value on release; applied and sent to `wpctl`.
    VolumeSet(u8),
    MuteToggle,
    MicMuteToggle,
    OpenPowerMenu,
    OpenVolumeMenu,
    OpenIslandMenu,
    PowerAction(power::Action),
    ConfigReloaded(Box<Config>),
    Ipc(Request),
}
