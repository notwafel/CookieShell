//! Layer surface views.

pub mod bar;
pub mod menu;
mod menu_header;
pub mod panel;
pub mod scrim;

use iced::widget::container;
use iced::{Background, Border};

use crate::theme::Theme;

/// Container style shared by shell surfaces: the window radius and border plus
/// the matching shell shadow. `shadows` is that surface's sub-toggle.
pub(crate) fn surface_style(theme: &Theme, shadows: bool) -> container::Style {
    let style = &theme.window_style;
    container::Style {
        text_color: Some(theme.palette.fg),
        background: Some(Background::Color(theme.palette.bg)),
        border: Border {
            color: theme.palette.border,
            width: style.border,
            radius: style.corner_radius.into(),
        },
        shadow: style.shell().shadow(shadows, theme.metrics.bar_padding),
        ..container::Style::default()
    }
}
