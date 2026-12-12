//! Application messages shared by every surface and service.

use iced::window::Id;
use iced_exwlshell::shell::ShellInfo;

use crate::config::Config;
use crate::ipc::proto::StateSnapshot;
use crate::ipc::server::Request;
use crate::services::ServiceState;
use crate::services::audio::AudioState;
use crate::services::battery::BatteryState;
use crate::services::bluetooth::BtState;
use crate::services::mpris::{self, PlayerState};
use crate::services::network::WifiState;
use crate::services::power;
use crate::services::sysinfo::Snapshot;
use crate::services::tray::{self, dbusmenu::MenuRow};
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
    /// Default sink/source reading, or why `wpctl` did not answer.
    Audio(ServiceState<AudioState>),
    /// WiFi reading, or why NetworkManager did not answer.
    Network(ServiceState<WifiState>),
    /// Bluetooth adapter and devices, or why BlueZ did not answer.
    Bluetooth(ServiceState<BtState>),
    /// Battery reading, or why there is no battery.
    Battery(ServiceState<BatteryState>),
    /// Result of a volume or mute command; only failures carry text.
    AudioCommand(Result<(), String>),
    /// One wheel notch on the volume icon.
    VolumeStep(i8),
    /// Apply wheel notches coalesced inside the debounce window.
    VolumeFlush,
    /// Slider value while dragging; not sent to `wpctl`.
    VolumePreview(u8),
    /// Slider value on release; applied and sent to `wpctl`.
    VolumeSet(u8),
    MuteToggle,
    MicMuteToggle,
    /// MPRIS player reading, or why no player answered.
    Music(ServiceState<PlayerState>),
    /// Tray items and mode, or why the tray is unavailable.
    Tray(ServiceState<tray::TrayState>),
    /// Tray icon click: open that item's DBusMenu.
    OpenTrayMenu(String),
    /// Overflow chevron: list the tray items that did not fit.
    OpenTrayList,
    /// A tray layout was read; `Err` carries the failure text.
    TrayMenuOpened {
        service: String,
        path: String,
        rows: Result<Vec<MenuRow>, String>,
    },
    /// One tray menu row was clicked.
    TrayMenuClick {
        service: String,
        path: String,
        id: i32,
    },
    /// Layout re-read after a click, applied only while that menu is open.
    TrayMenuRefresh {
        service: String,
        path: String,
        rows: Result<Vec<MenuRow>, String>,
    },
    /// 250 ms tick that advances the stored playback position.
    MusicTick,
    /// A player control from the Music tab or the island menu.
    MusicAction(mpris::Command),
    /// Progress-bar drag, as a fraction of the track; no command is sent.
    MusicSeekPreview(f32),
    /// Progress-bar release, as a fraction of the track.
    MusicSeek(f32),
    /// Artwork loaded out of band for `url`; `None` means the load failed.
    MusicArt {
        url: String,
        bytes: Option<Vec<u8>>,
    },
    /// Lyrics loaded out of band for the track with this cache key.
    Lyrics {
        key: String,
        result: Result<Vec<crate::util::lrc::LrcLine>, crate::services::lyrics::Error>,
    },
    /// Result of a player command; only failures carry text.
    MusicCommand(Result<(), String>),
    OpenPowerMenu,
    OpenVolumeMenu,
    OpenIslandMenu,
    PowerAction(power::Action),
    ConfigReloaded(Box<Config>),
    Ipc(Request),
}

impl Message {
    /// Whether this is explicit user intent.
    ///
    /// Periodic polls and command results are not: they must never disarm a
    /// power confirmation that is waiting for its second click.
    pub fn is_user_input(&self) -> bool {
        matches!(
            self,
            Message::Event(_)
                | Message::Escape
                | Message::DesktopPressed(_)
                | Message::SystemShortcut(_)
                | Message::AboutUpdate
                | Message::IslandToggle
                | Message::IslandTab(_)
                | Message::LyricsToggle
                | Message::PanelDismiss
                | Message::VolumeStep(_)
                | Message::VolumePreview(_)
                | Message::VolumeSet(_)
                | Message::MuteToggle
                | Message::MicMuteToggle
                | Message::MusicAction(_)
                | Message::MusicSeekPreview(_)
                | Message::MusicSeek(_)
                | Message::OpenPowerMenu
                | Message::OpenVolumeMenu
                | Message::OpenIslandMenu
                | Message::OpenTrayMenu(_)
                | Message::OpenTrayList
                | Message::TrayMenuClick { .. }
                | Message::PowerAction(_)
                | Message::Ipc(_)
        )
    }
}
