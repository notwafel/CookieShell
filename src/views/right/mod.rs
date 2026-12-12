//! Right zone: power, volume and status icons.
//!
//! Unavailable modules render nothing; the power button is always present.

pub mod power;
pub mod status;
pub mod tray;

use iced::widget::button::Status;
use iced::widget::{Row, button};
use iced::{Alignment, Background, Border, Color, Element};

use crate::app::{App, Message};
use crate::services::ServiceState;
use crate::services::network::WifiState;
use crate::theme::Theme;
use crate::widgets::icon;

pub use tray::TrayIcon;

/// Everything the right zone renders for one frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RightModel {
    /// Active WiFi connection, or the radio being off.
    pub wifi: Option<WifiState>,
    /// Bluetooth adapter powered; `None` while BlueZ is unavailable.
    pub bt: Option<bool>,
    /// `(volume percent, muted)` while `wpctl` answers.
    pub volume: Option<(u8, bool)>,
    /// `(battery percent, charging)`.
    pub battery: Option<(u8, bool)>,
    /// Tray icons that fit the bar, rendered after the volume icon.
    pub tray: Vec<TrayIcon>,
    /// Tray items past `tray.max_items`; drives the overflow chevron.
    pub tray_more: usize,
}

impl RightModel {
    pub fn from(app: &App) -> Self {
        let tray = match &app.tray {
            ServiceState::Ready(state) => state.items.as_slice(),
            ServiceState::Unavailable(_) => &[],
        };
        let (shown, rest) = tray::visible(tray, app.cfg.modules.tray.max_items);
        Self {
            wifi: match &app.network {
                ServiceState::Ready(network) => Some(network.clone()),
                ServiceState::Unavailable(_) => None,
            },
            bt: match &app.bluetooth {
                ServiceState::Ready(state) => Some(state.enabled),
                ServiceState::Unavailable(_) => None,
            },
            volume: match &app.audio {
                ServiceState::Ready(audio) => Some((audio.volume, audio.muted)),
                ServiceState::Unavailable(_) => None,
            },
            battery: match &app.battery {
                ServiceState::Ready(state) => Some((state.percent, state.charging)),
                ServiceState::Unavailable(_) => None,
            },
            tray: shown.iter().map(TrayIcon::from_item).collect(),
            tray_more: rest.len(),
        }
    }
}

/// `row![power, wifi, bt, volume, tray, battery]` with missing modules omitted.
pub fn view(app: &App) -> Element<'_, Message> {
    let model = RightModel::from(app);
    let theme = &app.theme;

    let mut zone = Row::new()
        .align_y(Alignment::Center)
        .spacing(6)
        .push(power::button(theme));

    if let Some(wifi) = &model.wifi {
        zone = zone.push(status::wifi(wifi, theme));
    }
    if let Some(enabled) = model.bt {
        zone = zone.push(status::bluetooth(enabled, theme));
    }
    if let Some((_volume, muted)) = model.volume {
        zone = zone.push(status::volume(muted, theme));
    }
    for tray_icon in &model.tray {
        zone = zone.push(tray::button(tray_icon, theme));
    }
    if model.tray_more > 0 {
        zone = zone.push(tray::chevron(theme));
    }
    if let Some((percent, charging)) = model.battery {
        zone = zone.push(status::battery(percent, charging, theme));
    }

    zone.into()
}

/// A compact icon button; hover tints the background.
pub(crate) fn icon_button<'a>(
    bytes: &'static [u8],
    color: Color,
    theme: &Theme,
    on_press: Message,
) -> Element<'a, Message> {
    let size = icon_size(theme);
    let padding = ((theme.metrics.bar_height - size) / 2.0 - 1.0).max(2.0) as u16;
    let hover = Color {
        a: 0.10,
        ..theme.palette.fg
    };

    button(icon::icon(bytes, size, color))
        .padding([padding, padding])
        .on_press(on_press)
        .style(move |_theme, status| button::Style {
            background: matches!(status, Status::Hovered | Status::Pressed)
                .then_some(Background::Color(hover)),
            text_color: color,
            border: Border::default().rounded(6),
            ..button::Style::default()
        })
        .into()
}

/// Icon side scaled from the bar height.
pub(crate) fn icon_size(theme: &Theme) -> f32 {
    (theme.metrics.bar_height * 0.45).clamp(14.0, 22.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::services::audio::AudioState;
    use crate::services::battery::BatteryState;
    use crate::services::bluetooth::BtState;

    fn audio(volume: u8, muted: bool) -> ServiceState<AudioState> {
        ServiceState::Ready(AudioState {
            volume,
            muted,
            mic_volume: 0,
            mic_muted: false,
            mic_available: false,
        })
    }

    #[test]
    fn model_reads_the_audio_state() {
        let mut app = App::new(Config::default());
        assert_eq!(RightModel::from(&app).volume, None);

        app.audio = audio(40, true);
        assert_eq!(RightModel::from(&app).volume, Some((40, true)));
    }

    #[test]
    fn model_reads_the_status_services() {
        let mut app = App::new(Config::default());
        let model = RightModel::from(&app);
        assert_eq!(model.wifi, None);
        assert_eq!(model.bt, None);
        assert_eq!(model.battery, None);

        app.network = ServiceState::Ready(WifiState {
            ssid: "home".to_owned(),
            strength: 60,
            secured: true,
            enabled: true,
            ip: Some("10.0.0.5".to_owned()),
        });
        app.bluetooth = ServiceState::Ready(BtState {
            enabled: true,
            devices: Vec::new(),
        });
        app.battery = ServiceState::Ready(BatteryState {
            percent: 55,
            charging: true,
        });

        let model = RightModel::from(&app);
        assert_eq!(
            model.wifi.as_ref().map(|wifi| wifi.ssid.as_str()),
            Some("home")
        );
        assert_eq!(model.bt, Some(true));
        assert_eq!(model.battery, Some((55, true)));
    }

    #[test]
    fn view_builds_with_every_status() {
        let mut app = App::new(Config::default());
        app.network = ServiceState::Ready(WifiState {
            ssid: "home".to_owned(),
            strength: 60,
            secured: true,
            enabled: true,
            ip: Some("10.0.0.5".to_owned()),
        });
        app.bluetooth = ServiceState::Ready(BtState {
            enabled: false,
            devices: Vec::new(),
        });
        app.battery = ServiceState::Ready(BatteryState {
            percent: 12,
            charging: false,
        });
        let _ = view(&app);
    }

    #[test]
    fn view_builds_with_and_without_volume() {
        let mut app = App::new(Config::default());
        let _ = view(&app);
        app.audio = audio(70, false);
        let _ = view(&app);
    }
}
