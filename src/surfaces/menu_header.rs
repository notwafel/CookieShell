//! Menu header: title, subtitle and the optional tray icon.

use iced::widget::{column, container, text};
use iced::{Alignment, Element, Length};

use super::menu::HEADER_HEIGHT;
use crate::app::Message;
use crate::services::tray::Icon;
use crate::theme::{FontKind, Theme};

pub(super) fn view<'a>(
    title: &str,
    subtitle: &str,
    icon: Option<&'a Icon>,
    theme: &'a Theme,
) -> Element<'a, Message> {
    let labels = column![
        text(title.to_owned())
            .size(theme.text_size(theme.text.size))
            .font(theme.font(FontKind::Title))
            .color(theme.palette.fg),
        text(subtitle.to_owned())
            .size(theme.text_size(theme.text.size - 2.0))
            .font(theme.font(FontKind::Description))
            .color(theme.palette.muted),
    ]
    .spacing(2);

    let content: Element<'a, Message> = match icon {
        Some(icon) => iced::widget::row![icon_view(icon), labels]
            .spacing(10)
            .align_y(Alignment::Center)
            .into(),
        None => labels.into(),
    };

    container(content)
        .width(Length::Fill)
        .height(Length::Fixed(f32::from(HEADER_HEIGHT)))
        .align_y(Alignment::Center)
        .into()
}

fn icon_view<'a>(icon: &Icon) -> Element<'a, Message> {
    let size = (f32::from(HEADER_HEIGHT) * 0.5).clamp(18.0, 26.0);
    match icon {
        Icon::Image(handle) => iced::widget::image(handle.clone())
            .width(size)
            .height(size)
            .into(),
        Icon::Svg(handle) => iced::widget::svg(handle.clone())
            .width(size)
            .height(size)
            .into(),
    }
}
