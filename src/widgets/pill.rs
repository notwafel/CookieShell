//! Pill-shaped button for tabs and compact actions.

use iced::widget::button::{self, Status};
use iced::{Background, Border, Color, Element};

use crate::theme::Theme;

/// A pill button. `active` tints the background with the accent color and uses
/// accent text; `on_press` may be `None` for a pill that is not interactive.
/// `radius` is passed by the caller so bar pills can follow `[bar].radius`
/// without reshaping panel pills.
pub fn pill<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    active: bool,
    on_press: Option<M>,
    theme: &Theme,
    radius: f32,
) -> Element<'a, M> {
    let accent = theme.palette.accent;
    let surface = theme.palette.bg;
    let foreground = theme.palette.fg;
    let border = theme.palette.border;

    iced::widget::button(content)
        .padding([4, 10])
        .on_press_maybe(on_press)
        .style(move |_theme, status| {
            let hovered = matches!(status, Status::Hovered | Status::Pressed);
            let (background, text) = match (active, hovered) {
                (true, true) => (with_alpha(accent, 0.30), accent),
                (true, false) => (with_alpha(accent, 0.18), accent),
                (false, true) => (with_alpha(foreground, 0.08), foreground),
                (false, false) => (surface, foreground),
            };
            button::Style {
                background: Some(Background::Color(background)),
                text_color: text,
                border: Border {
                    color: if active {
                        with_alpha(accent, 0.35)
                    } else {
                        border
                    },
                    width: 1.0,
                    radius: radius.into(),
                },
                ..button::Style::default()
            }
        })
        .into()
}

fn with_alpha(color: Color, a: f32) -> Color {
    Color { a, ..color }
}
