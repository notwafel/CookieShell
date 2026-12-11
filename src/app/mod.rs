//! Application state, update router, subscriptions and surface views.

mod init;
pub mod message;
mod subs;
pub mod surfaces;
pub mod update;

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
use crate::model::panel::PanelState;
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
    pub clock_date: String,
    pub clock_time: String,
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
