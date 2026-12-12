//! The bar surface: left zone, collapsed island and right zone.

use iced::widget::{container, row};
use iced::{Alignment, Background, Border, Element, Length};

use crate::app::{App, Message};
use crate::views;

pub fn view(app: &App) -> Element<'_, Message> {
    let theme = &app.theme;
    let bg = theme.palette.bg;
    let border = theme.palette.border;
    let window = &theme.window_style;
    let radius = window.corner_radius;
    let border_width = window.border;
    let padding = theme.metrics.bar_padding as u16;
    let island = views::island::model(app);

    let content = row![
        container(views::left::view(app)).width(Length::Fill),
        views::island::collapsed(&island, theme),
        container(views::right::view(app)).align_right(Length::Fill),
    ]
    .align_y(Alignment::Center)
    .spacing(u32::from(padding / 2));

    // The bar is edge-anchored and fills its layer surface, so a shadow would
    // be clipped; `shell_bar` is documented as having no effect.
    container(content)
        .padding([0, padding])
        .width(Length::Fill)
        .height(Length::Fixed(theme.metrics.bar_height))
        .style(move |_theme| container::Style {
            background: Some(Background::Color(bg)),
            border: Border {
                color: border,
                width: border_width,
                radius: radius.into(),
            },
            ..container::Style::default()
        })
        .into()
}
