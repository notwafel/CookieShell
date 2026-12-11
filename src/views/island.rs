//! Collapsed island: date, clock, weather and volume.

use iced::widget::{container, mouse_area, row, text};
use iced::{Alignment, Background, Border, Element, Length};

use crate::app::Message;
use crate::model::island::IslandModel;
use crate::theme::Theme;
use crate::widgets::icon::{self, VOLUME};

/// Collapsed island; click anywhere toggles the panel.
///
/// The container height is the bar height whether or not weather or volume
/// are present, so a missing module never resizes the island.
pub fn collapsed<'a>(model: &IslandModel, theme: &'a Theme) -> Element<'a, Message> {
    let size = theme.text.size;
    let fg = theme.palette.fg;
    let muted = theme.palette.muted;
    let bg = theme.palette.bg;
    let border = theme.palette.border;
    let radius = theme.metrics.island_radius;
    let height = theme.metrics.bar_height;
    let padding = (theme.metrics.bar_padding / 2.0) as u16;
    let spacing = f32::from(padding);

    let mut parts = row![
        text(model.date.clone()).size(size).color(muted),
        text(model.time.clone()).size(size).color(fg),
    ]
    .align_y(Alignment::Center)
    .spacing(spacing);

    if let Some(weather) = &model.temp {
        parts = parts.push(text(weather.clone()).size(size).color(muted));
    }

    if let Some(volume) = model.volume {
        parts = parts.push(
            row![
                icon::icon(VOLUME, size, muted),
                text(format!("{volume}%")).size(size).color(muted),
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
                    width: 1.0,
                    radius: radius.into(),
                },
                ..container::Style::default()
            }),
    )
    .on_press(Message::IslandToggle)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    fn theme() -> Theme {
        Theme::from_config(&Config::default())
    }

    fn model(temp: Option<&str>, volume: Option<u8>) -> IslandModel {
        IslandModel {
            width: 320.0,
            date: "Fri · 11/12".to_owned(),
            time: "18:59".to_owned(),
            temp: temp.map(str::to_owned),
            volume,
        }
    }

    #[test]
    fn builds_with_every_part_and_with_none() {
        let full = model(Some("Overcast 3°"), Some(45));
        let _ = collapsed(&full, &theme());
        let bare = model(None, None);
        let _ = collapsed(&bare, &theme());
    }
}
