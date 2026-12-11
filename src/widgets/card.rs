//! Translucent rounded container used inside the panel.

use iced::widget::container;
use iced::{Background, Border, Element};

use crate::theme::Theme;

/// A translucent card with the theme's panel radius and background.
pub fn card<'a, M: 'a>(content: impl Into<Element<'a, M>>, theme: &Theme) -> Element<'a, M> {
    let background = theme.palette.bg;
    let text = theme.palette.fg;
    let border = theme.palette.border;
    let radius = theme.metrics.island_radius;
    let padding = theme.metrics.bar_padding;

    container(content)
        .padding(padding)
        .style(move |_theme| container::Style {
            text_color: Some(text),
            background: Some(Background::Color(background)),
            border: Border {
                color: border,
                width: 1.0,
                radius: radius.into(),
            },
            ..container::Style::default()
        })
        .into()
}
