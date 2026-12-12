//! Status icons: volume (with scroll) and battery.

use iced::widget::{mouse_area, row, text};
use iced::{Alignment, Element, mouse};

use crate::app::{App, Message};
use crate::services::ServiceState;
use crate::services::audio::AudioState;
use crate::surfaces::menu::{MenuEntry, MenuKind, MenuState};
use crate::theme::Theme;
use crate::widgets::icon::{self, BATTERY, VOLUME, VOLUME_MUTED};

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

/// Battery icon and percent; red when low.
pub fn battery<'a>(percent: u8, theme: &Theme) -> Element<'a, Message> {
    let color = if percent <= 15 {
        theme.palette.danger
    } else {
        theme.palette.fg
    };

    row![
        icon::icon(BATTERY, super::icon_size(theme), color),
        text(format!("{percent}%"))
            .size(theme.text.size - 2.0)
            .color(color),
    ]
    .align_y(Alignment::Center)
    .spacing(3)
    .into()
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
