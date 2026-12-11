//! Initial application state.

use chrono::Local;

use crate::config::Config;
use crate::ipc::proto::StateSnapshot;
use crate::model::desktops::DesktopSet;
use crate::model::feed::FeedState;
use crate::model::island::IslandState;
use crate::model::panel::PanelState;
use crate::services::ServiceState;
use crate::services::hostinfo;
use crate::theme::Theme;
use crate::util::time::bar_clock;

use super::App;
use super::surfaces::Registry;

impl App {
    pub fn new(cfg: Config) -> Self {
        let theme = Theme::from_config(&cfg);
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
            wifi: None,
            battery: None,
            volume: None,
            clock_date,
            clock_time,
            last_camera_change: None,
            last_camera: None,
            snap_sent: false,
        }
    }
}
