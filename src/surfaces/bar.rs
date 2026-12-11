//! The bar surface: left zone, collapsed island and right zone.

use iced::widget::{container, row};
use iced::{Alignment, Background, Border, Element, Length};

use crate::app::{App, Message};
use crate::model::island::IslandModel;
use crate::views;

pub fn view(app: &App) -> Element<'_, Message> {
    let theme = &app.theme;
    let bg = theme.palette.bg;
    let border = theme.palette.border;
    let radius = theme.metrics.bar_radius;
    let padding = theme.metrics.bar_padding as u16;
    let island = IslandModel::from_app(app);

    let content = row![
        views::left::view(app),
        container(views::island::collapsed(&island, theme)).center_x(Length::Fill),
        views::right::view(app),
    ]
    .align_y(Alignment::Center)
    .spacing(u32::from(padding / 2));

    container(content)
        .padding([0, padding])
        .width(Length::Fill)
        .height(Length::Fixed(theme.metrics.bar_height))
        .style(move |_theme| container::Style {
            background: Some(Background::Color(bg)),
            border: Border {
                color: border,
                width: 1.0,
                radius: radius.into(),
            },
            ..container::Style::default()
        })
        .into()
}
