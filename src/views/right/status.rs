//! Status icons: wifi bars, bluetooth, volume (with scroll) and battery.

use iced::widget::{Row, Space, container, mouse_area, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, mouse};

use crate::app::{App, Message};
use crate::services::ServiceState;
use crate::services::audio::AudioState;
use crate::services::network::{WifiState, signal_bars};
use crate::surfaces::menu::{MenuEntry, MenuKind, MenuState};
use crate::theme::{FontKind, Theme};
use crate::widgets::icon::{self, BATTERY, BLUETOOTH, VOLUME, VOLUME_MUTED, WIFI};

/// Four bars filled by signal strength, or the slashed icon when off.
pub fn wifi<'a>(state: &WifiState, theme: &Theme) -> Element<'a, Message> {
    if !state.enabled || state.ssid.is_empty() {
        return icon::icon(WIFI, super::icon_size(theme), theme.palette.muted);
    }

    let filled = signal_bars(state.strength);
    let size = super::icon_size(theme);
    // Bars and gaps sum to `size`, so the cluster matches the off icon width.
    let bar_width = size / 6.0;
    let mut bars = Row::new()
        .align_y(Alignment::End)
        .height(Length::Fixed(size))
        .spacing(size / 9.0);

    for level in 1..=4u8 {
        let height = size * f32::from(level) / 5.0;
        let color = if level <= filled {
            theme.palette.fg
        } else {
            Color {
                a: 0.25,
                ..theme.palette.muted
            }
        };
        bars = bars.push(
            container(Space::new())
                .width(Length::Fixed(bar_width))
                .height(Length::Fixed(height))
                .style(move |_| container::Style {
                    background: Some(Background::Color(color)),
                    border: Border::default().rounded(1),
                    ..container::Style::default()
                }),
        );
    }

    bars.into()
}

/// Bluetooth glyph, dimmed while the adapter is off.
pub fn bluetooth<'a>(enabled: bool, theme: &Theme) -> Element<'a, Message> {
    let color = if enabled {
        theme.palette.fg
    } else {
        theme.palette.muted
    };
    icon::icon(BLUETOOTH, super::icon_size(theme), color)
}

/// Volume icon; click opens the volume menu, scroll steps the volume.
pub fn volume<'a>(muted: bool, theme: &Theme) -> Element<'a, Message> {
    let (bytes, color) = if muted {
        (VOLUME_MUTED, theme.palette.muted)
    } else {
        (VOLUME, theme.palette.fg)
    };

    mouse_area(super::icon_button(
        bytes,
        color,
        theme,
        Message::OpenVolumeMenu,
    ))
    .on_scroll(|delta| Message::VolumeStep(scroll_direction(delta)))
    .into()
}

/// Battery icon and percent; red when low, accent while charging.
pub fn battery<'a>(percent: u8, charging: bool, theme: &Theme) -> Element<'a, Message> {
    let color = battery_color(percent, charging, theme);

    row![
        icon::icon(BATTERY, super::icon_size(theme), color),
        text(format!("{percent}%"))
            .size(theme.text_size(theme.text.size - 2.0))
            .font(theme.font(FontKind::Number))
            .color(color),
    ]
    .align_y(Alignment::Center)
    .spacing(3)
    .into()
}

/// Low charge wins over charging, so a nearly empty battery stays red.
fn battery_color(percent: u8, charging: bool, theme: &Theme) -> Color {
    if percent <= 15 {
        theme.palette.danger
    } else if charging {
        theme.palette.accent
    } else {
        theme.palette.fg
    }
}

/// Volume menu: slider, sink mute and microphone mute.
pub fn menu(app: &App) -> MenuState {
    let audio = match &app.audio {
        ServiceState::Ready(audio) => *audio,
        ServiceState::Unavailable(_) => AudioState {
            volume: 0,
            muted: false,
            mic_volume: 0,
            mic_muted: false,
            mic_available: false,
        },
    };

    let mut entries = vec![MenuEntry::row(
        if audio.muted { "Unmute" } else { "Mute" },
        Some(Message::MuteToggle),
    )];
    if audio.mic_available {
        entries.push(MenuEntry::separator());
        entries.push(MenuEntry::row(
            if audio.mic_muted {
                "Unmute microphone"
            } else {
                "Mute microphone"
            },
            Some(Message::MicMuteToggle),
        ));
    }

    MenuState {
        open: true,
        kind: MenuKind::Volume,
        header: Some((
            "Volume".to_owned(),
            if audio.muted {
                "Muted".to_owned()
            } else {
                format!("{}%", audio.volume)
            },
        )),
        icon: None,
        entries,
        slider: Some(audio.volume),
    }
}

/// `1` up, `-1` down, `0` when the wheel did not move vertically.
pub fn scroll_direction(delta: mouse::ScrollDelta) -> i8 {
    let y = match delta {
        mouse::ScrollDelta::Lines { y, .. } | mouse::ScrollDelta::Pixels { y, .. } => y,
    };
    if y > 0.0 {
        1
    } else if y < 0.0 {
        -1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn scroll_direction_reads_the_vertical_delta() {
        assert_eq!(
            scroll_direction(mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 }),
            1
        );
        assert_eq!(
            scroll_direction(mouse::ScrollDelta::Lines { x: 0.0, y: -2.0 }),
            -1
        );
        assert_eq!(
            scroll_direction(mouse::ScrollDelta::Pixels { x: 0.0, y: 12.0 }),
            1
        );
        assert_eq!(
            scroll_direction(mouse::ScrollDelta::Pixels { x: 0.0, y: 0.0 }),
            0
        );
    }

    #[test]
    fn battery_color_prefers_danger_then_accent() {
        let theme = Theme::from_config(&Config::default());
        assert_eq!(battery_color(10, true, &theme), theme.palette.danger);
        assert_eq!(battery_color(80, true, &theme), theme.palette.accent);
        assert_eq!(battery_color(80, false, &theme), theme.palette.fg);
    }

    #[test]
    fn wifi_bars_and_off_icon_build() {
        let theme = Theme::from_config(&Config::default());
        let connected = WifiState {
            ssid: "home".to_owned(),
            strength: 70,
            secured: true,
            enabled: true,
            ip: Some("10.0.0.5".to_owned()),
        };
        let _ = wifi(&connected, &theme);
        let _ = wifi(&WifiState::default(), &theme);
        let _ = bluetooth(true, &theme);
        let _ = bluetooth(false, &theme);
    }

    #[test]
    fn volume_menu_reflects_the_audio_state() {
        let mut app = App::new(Config::default());
        app.audio = ServiceState::Ready(AudioState {
            volume: 45,
            muted: true,
            mic_volume: 30,
            mic_muted: false,
            mic_available: true,
        });
        let menu = menu(&app);
        assert_eq!(menu.kind, MenuKind::Volume);
        assert_eq!(menu.slider, Some(45));
        assert_eq!(menu.header, Some(("Volume".to_owned(), "Muted".to_owned())));
        assert_eq!(menu.entries[0].label, "Unmute");
        assert_eq!(menu.entries[2].label, "Mute microphone");
    }

    #[test]
    fn volume_menu_hides_the_microphone_without_a_source() {
        let mut app = App::new(Config::default());
        app.audio = ServiceState::Ready(AudioState {
            volume: 45,
            muted: false,
            mic_volume: 0,
            mic_muted: false,
            mic_available: false,
        });
        let menu = menu(&app);
        assert_eq!(menu.entries.len(), 1);
        assert_eq!(menu.entries[0].label, "Mute");
    }
}
