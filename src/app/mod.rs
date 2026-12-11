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
use crate::model::panel::PanelState;
use crate::services::weather::Weather;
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
    /// Audio volume in percent; stays `None` until Task 13 wires the service.
    pub volume: Option<u8>,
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
            Some(Role::Panel | Role::Scrim | Role::Menu) | None => {
                iced::widget::container(iced::widget::text("")).into()
            }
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
mod tests {
    use super::*;
    use crate::config::DesktopItem;
    use crate::ipc::proto::{OutputInfo, ScreenWindow, StateSnapshot};
    use iced_exwlshell::shell::ShellInfo;
    use std::time::Duration;

    fn shell(id: Id) -> ShellInfo {
        ShellInfo {
            window: id,
            shell: ShellType::LayerShell,
        }
    }

    #[test]
    fn bar_settings_match_config() {
        let mut cfg = Config::default();
        cfg.bar.height = 40;
        cfg.bar.margin = 6;
        let s = bar_layer_settings(&cfg);
        assert_eq!(s.exclusive_zone, 40);
        assert_eq!(s.margin.top, 6);
        assert_eq!(s.size, LayerSize::fill_width(40));
    }

    #[test]
    fn offline_feed_keeps_ui_alive() {
        let mut app = App::new(Config::default());
        let _ = app.update(Message::DriftwmOffline);
        assert!(matches!(app.feed, FeedState::Offline));
        assert!(app.desktop_state.views.is_empty());
    }

    #[test]
    fn active_desktop_follows_bar_output_camera() {
        let mut cfg = Config::default();
        cfg.bar.output = "DP-2".to_owned();
        cfg.desktops.items = vec![
            DesktopItem {
                name: "one".to_owned(),
                label: "1".to_owned(),
                x: 0.0,
                y: 0.0,
                zoom: 1.0,
            },
            DesktopItem {
                name: "two".to_owned(),
                label: "2".to_owned(),
                x: 2000.0,
                y: 0.0,
                zoom: 1.0,
            },
        ];
        let mut app = App::new(cfg);
        let snapshot = StateSnapshot {
            camera: Some([0.0, 0.0]),
            outputs: vec![OutputInfo {
                name: "DP-2".to_owned(),
                camera: [2000.0, 0.0],
                ..Default::default()
            }],
            ..Default::default()
        };
        let _ = app.update(Message::Driftwm(snapshot));
        assert_eq!(app.desktop_state.active, Some(1));
    }

    #[test]
    fn camera_change_resets_snap_idle_timer() {
        let mut app = App::new(Config::default());
        let before = Instant::now() - Duration::from_secs(10);
        app.snap_sent = true;
        app.last_camera = Some([0.0, 0.0]);
        app.last_camera_change = Some(before);
        let snapshot = StateSnapshot {
            camera: Some([100.0, 0.0]),
            ..Default::default()
        };
        let _ = app.update(Message::Driftwm(snapshot));
        assert!(!app.snap_sent);
        assert_eq!(app.last_camera, Some([100.0, 0.0]));
        let after = app.last_camera_change.unwrap();
        assert!(after > before, "camera change restarts the idle clock");
    }

    fn snap_app(idle_ms: u64) -> App {
        let mut cfg = Config::default();
        cfg.desktops.mode = "fixed".to_owned();
        cfg.desktops.snap_back = true;
        cfg.desktops.idle_ms = idle_ms;
        cfg.desktops.items = vec![DesktopItem {
            name: "one".to_owned(),
            label: "1".to_owned(),
            x: 0.0,
            y: 0.0,
            zoom: 1.0,
        }];
        let mut app = App::new(cfg);
        let _ = app.update(Message::Driftwm(StateSnapshot {
            camera: Some([0.0, 0.0]),
            ..Default::default()
        }));
        let _ = app.update(Message::Driftwm(StateSnapshot {
            camera: Some([5000.0, 0.0]),
            ..Default::default()
        }));
        assert_eq!(app.desktop_state.active, Some(0));
        app
    }

    #[test]
    fn fixed_mode_does_not_snap_before_idle() {
        let mut app = snap_app(60_000);
        let _ = app.update(Message::Tick);
        assert!(!app.snap_sent, "first tick must not snap");
    }

    #[test]
    fn fixed_mode_snaps_once_after_idle() {
        let mut app = snap_app(0);
        let _ = app.update(Message::Tick);
        assert!(app.snap_sent, "past idle_ms the snap is sent once");
        let after_snap = app.last_camera_change;

        let _ = app.update(Message::Tick);
        assert_eq!(app.last_camera_change, after_snap, "guard blocks a repeat");
    }

    #[test]
    fn offline_resets_snap_guard_and_rearms() {
        let mut app = snap_app(0);
        let _ = app.update(Message::Tick);
        assert!(app.snap_sent);

        let _ = app.update(Message::DriftwmOffline);
        assert!(!app.snap_sent);

        // Reconnect with the same camera: the idle clock restarted at offline
        // and must still drive a second snap attempt.
        let _ = app.update(Message::Driftwm(StateSnapshot {
            camera: Some([5000.0, 0.0]),
            ..Default::default()
        }));
        assert_eq!(app.last_camera, Some([5000.0, 0.0]));
        let _ = app.update(Message::Tick);
        assert!(app.snap_sent, "snap is attempted again after reconnect");
    }

    #[test]
    fn shell_appeared_falls_back_to_bar() {
        let mut app = App::new(Config::default());
        let id = Id::unique();
        let _ = app.update(Message::ShellAppeared(shell(id)));
        assert_eq!(app.registry.get(Role::Bar), Some(id));
    }

    #[test]
    fn reserved_non_bar_surface_is_not_the_bar() {
        let mut app = App::new(Config::default());
        let id = app.registry.reserve(Role::Panel);
        let _ = app.update(Message::ShellAppeared(shell(id)));
        assert_eq!(app.registry.get(Role::Panel), Some(id));
        assert_eq!(app.registry.get(Role::Bar), None);
    }

    #[test]
    fn fullscreen_hides_open_bar() {
        let mut app = App::new(Config::default());
        let bar = app.registry.reserve(Role::Bar);
        let _ = app.update(Message::ShellAppeared(shell(bar)));
        assert_eq!(app.registry.get(Role::Bar), Some(bar));

        let snapshot = StateSnapshot {
            fullscreen: Some(ScreenWindow::default()),
            ..Default::default()
        };
        let _ = app.update(Message::Driftwm(snapshot));
        assert_eq!(app.registry.get(Role::Bar), None);
    }
}
