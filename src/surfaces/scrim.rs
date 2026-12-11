//! Click-catching scrim under the panel; any click dismisses the panel.

use iced::widget::{Space, container, mouse_area};
use iced::{Background, Color, Element, Length};

use crate::app::Message;

pub fn view() -> Element<'static, Message> {
    let fill = container(Space::new())
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_| container::Style {
            background: Some(Background::Color(Color {
                a: 0.25,
                ..Color::BLACK
            })),
            ..container::Style::default()
        });

    mouse_area(fill).on_press(Message::PanelDismiss).into()
}
