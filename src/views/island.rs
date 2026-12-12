//! Collapsed island: date, clock, weather and volume.

use iced::widget::{Stack, container, mouse_area, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length};

use crate::app::{App, Message};
use crate::model::island::{IslandModel, weather_text};
use crate::services::ServiceState;
use crate::services::mpris::{self, Playback};
use crate::surfaces::menu::{MenuEntry, MenuKind, MenuState};
use crate::theme::{FontKind, Theme};
use crate::widgets::icon::{self, VOLUME};
use crate::widgets::shape_fill;

/// Assemble the island view model from app state. Hidden modules become
/// `None`, so the row keeps its height instead of collapsing to an empty part.
pub fn model(app: &App) -> IslandModel {
    IslandModel {
        width: app.island.width.value,
        date: app.clock_date.clone(),
        time: app.clock_time.clone(),
        temp: if app.cfg.island.show_weather {
            app.weather.as_ref().map(weather_text)
        } else {
            None
        },
        volume: if app.cfg.island.show_volume {
            match &app.audio {
                ServiceState::Ready(audio) => Some(audio.volume),
                ServiceState::Unavailable(_) => None,
            }
        } else {
            None
        },
    }
}

/// Collapsed island; click anywhere toggles the panel.
///
/// The container height is the bar height whether or not weather or volume
/// are present, so a missing module never resizes the island.
pub fn collapsed<'a>(model: &IslandModel, theme: &'a Theme) -> Element<'a, Message> {
    let size = theme.text.size;
    let text_size = theme.text_size(size);
    let fg = theme.palette.fg;
    let muted = theme.palette.muted;
    let bg = theme.palette.bg;
    let border = theme.palette.border;
    let radius = theme.window_style.corner_radius;
    let border_width = theme.window_style.border;
    let height = theme.metrics.bar_height;
    let padding = (theme.metrics.bar_padding / 2.0) as u16;
    let spacing = f32::from(padding);

    let mut parts = row![
        text(model.date.clone())
            .size(text_size)
            .font(theme.font(FontKind::Text))
            .color(muted),
        text(model.time.clone())
            .size(text_size)
            .font(theme.font(FontKind::Number))
            .color(fg),
    ]
    .align_y(Alignment::Center)
    .spacing(spacing);

    if let Some(weather) = &model.temp {
        parts = parts.push(weather_label(weather.clone(), text_size, theme));
    }

    if let Some(volume) = model.volume {
        parts = parts.push(
            row![
                icon::icon(VOLUME, size, muted),
                text(format!("{volume}%"))
                    .size(text_size)
                    .font(theme.font(FontKind::Number))
                    .color(muted),
            ]
            .align_y(Alignment::Center)
            .spacing(4),
        );
    }

    mouse_area(
        container(parts)
            .width(Length::Fixed(model.width))
            .center_y(Length::Fixed(height))
            .align_x(iced::alignment::Horizontal::Center)
            .padding([0, padding])
            .clip(true)
            .style(move |_| container::Style {
                text_color: Some(fg),
                background: Some(Background::Color(bg)),
                border: Border {
                    color: border,
                    width: border_width,
                    radius: radius.into(),
                },
                ..container::Style::default()
            }),
    )
    .on_press(Message::IslandToggle)
    .on_right_press(Message::OpenIslandMenu)
    .into()
}

/// Weather readout over the configured shape; the label is the stack base so
/// it keeps its natural width, and the low-alpha badge sits under it.
fn weather_label<'a>(label: String, size: f32, theme: &Theme) -> Element<'a, Message> {
    let height = badge_height(size);
    let text = container(
        text(label)
            .size(size)
            .font(theme.font(FontKind::Text))
            .color(theme.palette.muted),
    )
    .center_y(height);
    let badge = shape_fill(
        theme.shape,
        height,
        Color {
            a: 0.12,
            ..theme.palette.accent
        },
    );

    Stack::new().push(text).push_under(badge).into()
}

/// Height of the weather badge; the label's width still sizes the stack.
fn badge_height(text_size: f32) -> f32 {
    text_size * 1.6
}

/// Right-click quick menu: Play/Pause while a player exists, then Mute.
pub fn quick_menu(app: &App) -> MenuState {
    let mut entries = Vec::new();
    if let Some(label) = play_label(app) {
        entries.push(MenuEntry::row(
            label,
            Some(Message::MusicAction(mpris::Command::PlayPause)),
        ));
    }
    if let ServiceState::Ready(audio) = &app.audio {
        if !entries.is_empty() {
            entries.push(MenuEntry::separator());
        }
        entries.push(MenuEntry::row(
            if audio.muted { "Unmute" } else { "Mute" },
            Some(Message::MuteToggle),
        ));
    }

    MenuState {
        open: true,
        kind: MenuKind::Island,
        header: None,
        icon: None,
        entries,
        slider: None,
    }
}

/// Play/Pause entry label for the open player; `None` without a player.
pub fn play_label(app: &App) -> Option<&'static str> {
    match &app.music {
        ServiceState::Ready(player) => Some(if player.status == Playback::Playing {
            "Pause"
        } else {
            "Play"
        }),
        ServiceState::Unavailable(_) => None,
    }
}

#[cfg(test)]
mod tests;
