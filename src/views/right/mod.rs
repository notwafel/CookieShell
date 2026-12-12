//! Right zone: power, volume and status icons.
//!
//! Unavailable modules render nothing; the power button is always present.

pub mod power;
pub mod status;

use iced::widget::button::Status;
use iced::widget::{Row, button};
use iced::{Alignment, Background, Border, Color, Element};

use crate::app::{App, Message};
use crate::services::ServiceState;
use crate::theme::Theme;
use crate::widgets::icon;

/// One tray item; Task 17 fills the list and renders it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayIcon;

/// Everything the right zone renders for one frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RightModel {
    /// WiFi signal strength; Task 14 wires the network service.
    pub wifi: Option<u8>,
    /// Bluetooth adapter powered; Task 14 wires the service.
    pub bt: bool,
    /// `(volume percent, muted)` while `wpctl` answers.
    pub volume: Option<(u8, bool)>,
    /// `(battery percent, charging)`; Task 16 wires the service.
    pub battery: Option<(u8, bool)>,
    /// Tray icons, rendered after the volume icon; empty until Task 17.
    pub tray: Vec<TrayIcon>,
}

impl RightModel {
    pub fn from(app: &App) -> Self {
        Self {
            // The network service is Task 14; until then there is no strength.
            wifi: None,
            bt: false,
            volume: match &app.audio {
                ServiceState::Ready(audio) => Some((audio.volume, audio.muted)),
                ServiceState::Unavailable(_) => None,
            },
            battery: app.battery.map(|percent| (percent, false)),
            tray: Vec::new(),
        }
    }
}

/// `row![power, wifi, bt, volume, tray]` with the missing modules omitted.
pub fn view(app: &App) -> Element<'_, Message> {
    let model = RightModel::from(app);
    let theme = &app.theme;

    let mut zone = Row::new()
        .align_y(Alignment::Center)
        .spacing(6)
        .push(power::button(theme));

    if let Some((_volume, muted)) = model.volume {
        zone = zone.push(status::volume(muted, theme));
    }
    // Tray icons render after volume; Task 17 fills `model.tray`.
    for _icon in &model.tray {}
    if let Some((percent, _charging)) = model.battery {
        zone = zone.push(status::battery(percent, theme));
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
    fn view_builds_with_and_without_volume() {
        let mut app = App::new(Config::default());
        let _ = view(&app);
        app.audio = audio(70, false);
        let _ = view(&app);
    }
}
