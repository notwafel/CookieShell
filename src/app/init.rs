//! Initial application state.

use chrono::Local;

use crate::config::Config;
use crate::ipc::proto::StateSnapshot;
use crate::model::desktops::DesktopSet;
use crate::model::feed::FeedState;
use crate::model::island::IslandState;
use crate::model::lyrics::LyricsState;
use crate::model::panel::PanelState;
use crate::services::ServiceState;
use crate::services::hostinfo;
use crate::surfaces::menu::MenuState;
use crate::theme::{Theme, resolve_dynamic};
use crate::util::time::bar_clock;

use super::App;
use super::surfaces::Registry;

impl App {
    pub fn new(cfg: Config) -> Self {
        let theme = Theme::from_config_with(&cfg, resolve_dynamic(&cfg));
        let desktop_set = DesktopSet::from_config(&cfg.desktops).with_output(&cfg.bar.output);
        let desktop_state = desktop_set.views(&StateSnapshot::default(), None);
        let (clock_date, clock_time) = bar_clock(&Local::now());
        let island = IslandState::new(cfg.island.width_collapsed as f32);
        Self {
            cfg,
            theme,
            registry: Registry::default(),
            feed: FeedState::Offline,
            desktop_set,
            desktop_state,
            panel: PanelState::default(),
            island,
            weather: None,
            sys: ServiceState::Unavailable("waiting for the first sample"),
            host: hostinfo::read(),
            network: ServiceState::Unavailable("waiting for the first sample"),
            bluetooth: ServiceState::Unavailable("waiting for the first sample"),
            battery: ServiceState::Unavailable("waiting for the first sample"),
            audio: ServiceState::Unavailable("waiting for the first sample"),
            music: ServiceState::Unavailable("waiting for the first sample"),
            music_clock: None,
            music_seek_preview: None,
            music_art: None,
            lyrics: LyricsState::default(),
            tray: ServiceState::Unavailable("waiting for the first sample"),
            tray_menu: None,
            pending_tray_menu: None,
            menu: MenuState::default(),
            pending_confirm: None,
            last_volume_step: None,
            pending_volume_steps: 0,
            volume_preview: None,
            clock_date,
            clock_time,
            last_camera_change: None,
            last_camera: None,
            snap_sent: false,
        }
    }
}
