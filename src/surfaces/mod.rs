//! Layer surface views.

pub mod bar;
pub mod menu;
mod menu_header;
pub mod panel;
pub mod scrim;

use iced::widget::container;
use iced::{Background, Border};

use crate::theme::Theme;

/// Extra space around a shadowed panel/menu so its shadow is not clipped by
/// the layer surface; the content is inset by the same amount.
pub const SHADOW_MARGIN: u16 = 16;

/// Layer-surface margin for panels and menus; `0` when shell shadows are off
/// or too thin to draw.
pub fn shadow_margin(theme: &Theme) -> u16 {
    let shell = theme.window_style.shell();
    if shell.panels && shell.thickness > 0.0 {
        SHADOW_MARGIN
    } else {
        0
    }
}

/// Container style shared by shell surfaces: the window radius and border plus
/// the matching shell shadow. `shadows` is that surface's sub-toggle and
/// `margin` the room reserved for the shadow.
pub(crate) fn surface_style(theme: &Theme, shadows: bool, margin: f32) -> container::Style {
    let style = &theme.window_style;
    container::Style {
        text_color: Some(theme.palette.fg),
        background: Some(Background::Color(theme.palette.bg)),
        border: Border {
            color: theme.palette.border,
            width: style.border,
            radius: style.corner_radius.into(),
        },
        shadow: style.shell().shadow(shadows, margin),
        ..container::Style::default()
    }
}
