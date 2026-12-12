//! Application state, update router, subscriptions and surface views.

pub mod desktop_actions;
mod init;
pub mod message;
mod subs;
pub mod surfaces;
pub mod update;

use std::time::Instant;

use iced::window::Id;
use iced::{Element, Task};
use iced_exwlshell::redraw::Scope;
use iced_exwlshell::reexport::BlurOption;
use iced_exwlshell::reexport::{Anchor, KeyboardInteractivity, Layer, LayerSize, Margin};
use iced_exwlshell::settings::{ExWlSettings, LayerShellSettings, StartMode};
use iced_exwlshell::shell::ShellType;

use crate::config::Config;
use crate::model::desktops::{DesktopSet, DesktopState};
use crate::model::feed::FeedState;
use crate::model::island::IslandState;
use crate::model::lyrics::LyricsState;
use crate::model::music::MusicClock;
use crate::model::panel::PanelState;
use crate::services::ServiceState;
use crate::services::audio::AudioState;
use crate::services::battery::BatteryState;
use crate::services::bluetooth::BtState;
use crate::services::hostinfo::HostInfo;
use crate::services::mpris::PlayerState;
use crate::services::network::WifiState;
use crate::services::power;
use crate::services::sysinfo::Snapshot;
use crate::services::weather::Weather;
use crate::surfaces::menu::MenuState;
use crate::theme::Theme;

pub use message::Message;
pub use surfaces::{Registry, Role};

/// Namespace shared by the daemon call and every bar reopen.
pub const BAR_NAMESPACE: &str = "cookieshell-bar";

#[derive(Debug)]
pub struct App {
    pub cfg: Config,
    pub theme: Theme,
    pub registry: Registry,
    pub feed: FeedState,
    pub desktop_set: DesktopSet,
    pub desktop_state: DesktopState,
    pub panel: PanelState,
    pub island: IslandState,
    pub weather: Option<Weather>,
    /// Latest System tab poll; `Unavailable` renders every value as `—`.
    pub sys: ServiceState<Snapshot>,
    /// Static host facts, read once at startup; uptime and updates refresh.
    pub host: HostInfo,
    /// WiFi reading from NetworkManager.
    pub network: ServiceState<WifiState>,
    /// Bluetooth adapter and devices from BlueZ.
    pub bluetooth: ServiceState<BtState>,
    /// Battery reading from `/sys/class/power_supply`.
    pub battery: ServiceState<BatteryState>,
    /// Default sink and source reading from the audio service.
    pub audio: ServiceState<AudioState>,
    /// MPRIS player reading; `Unavailable` hides the Music tab body.
    pub music: ServiceState<PlayerState>,
    /// Authoritative position reading for interpolation; `None` without a player.
    pub music_clock: Option<MusicClock>,
    /// Progress fraction while dragging, before the seek is committed.
    pub music_seek_preview: Option<f32>,
    /// Last loaded artwork, kept across a transient `Unavailable` poll.
    pub music_art: Option<(String, iced::widget::image::Handle)>,
    /// Lyrics lines, active line and scroll spring for the current track.
    pub lyrics: LyricsState,
    /// Tray items and mode; `Unavailable` hides every tray icon.
    pub tray: ServiceState<crate::services::tray::TrayState>,
    /// `(service, path)` of the tray menu currently open, if any.
    pub tray_menu: Option<(String, String)>,
    /// Tray menu whose layout is still loading; a late layout is dropped if
    /// the user dismissed or picked another menu.
    pub pending_tray_menu: Option<(String, String)>,
    /// Contents of the open menu surface.
    pub menu: MenuState,
    /// Power action waiting for its second click within the confirm window.
    pub pending_confirm: Option<(power::Action, Instant)>,
    /// Instant of the last applied wheel step, for the 40 ms debounce.
    pub last_volume_step: Option<Instant>,
    /// Wheel steps that arrived inside one debounce window, applied on the
    /// next tick instead of being dropped.
    pub pending_volume_steps: i16,
    /// Slider value while dragging, before `wpctl` is told.
    pub volume_preview: Option<u8>,
    pub clock_date: String,
    pub clock_time: String,
    /// Instant of the last camera change; drives fixed-mode snap-back.
    pub last_camera_change: Option<Instant>,
    /// Last camera seen from the feed, to detect camera changes.
    pub last_camera: Option<[f64; 2]>,
    /// A fixed-mode snap was sent for the current camera position.
    pub snap_sent: bool,
}

impl App {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        update::update(self, message)
    }

    pub fn view(&self, id: Id) -> Element<'_, Message> {
        match self.registry.role(id) {
            Some(Role::Bar) => crate::surfaces::bar::view(self),
            Some(Role::Panel) => crate::surfaces::panel::view(self),
            Some(Role::Scrim) => crate::surfaces::scrim::view(),
            Some(Role::Menu) => crate::surfaces::menu::surface(self),
            None => iced::widget::container(iced::widget::text("")).into(),
        }
    }
}

pub fn run(cfg: Config) -> iced_exwlshell::Result {
    let boot = cfg.clone();
    iced_exwlshell::daemon(
        move || (App::new(boot.clone()), Task::none()),
        BAR_NAMESPACE,
        App::update,
        App::view,
    )
    .subscription(App::subscription)
    .redraw_scope(|message| match message {
        Message::Event(_) | Message::Tick => Scope::None,
        _ => Scope::All,
    })
    .on_new_shell(|info| {
        (info.shell == ShellType::LayerShell).then_some(Message::ShellAppeared(info))
    })
    .wl_settings(ExWlSettings {
        layer_settings: bar_layer_settings(&cfg),
        keep_compositor_alive: true,
        ..Default::default()
    })
    .run()
}

/// Bar layer surface: full width, with the top margin reserving its own space.
pub fn bar_layer_settings(cfg: &Config) -> LayerShellSettings {
    let bar = &cfg.bar;
    let start_mode = match bar.output.as_str() {
        "" | "auto" => StartMode::Active,
        name => StartMode::TargetScreen(name.to_owned()),
    };
    LayerShellSettings {
        anchor: Anchor::Top | Anchor::Left | Anchor::Right,
        layer: Layer::Top,
        exclusive_zone: bar.height as i32,
        size: LayerSize::fill_width(bar.height.max(1)),
        margin: Margin {
            top: bar.margin as i32,
            ..Default::default()
        },
        keyboard_interactivity: KeyboardInteractivity::None,
        start_mode,
        blur_option: BlurOption::FullRegion,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests;
