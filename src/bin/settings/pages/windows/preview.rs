//! Windows preview: focused and unfocused cards drawn with the live settings.

use iced::widget::{column, container, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Shadow, Vector};

use cookieshell::theme::{Theme, WindowStyle};

use crate::app::Settings;
use crate::design;
use crate::message::Message;

/// Focused and unfocused windows side by side, drawn with the live settings.
pub(super) fn previews<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let style = &theme.window_style;
    let focused = window_preview(
        "Focused window",
        theme.palette.accent,
        style.shadow_alpha(),
        style.shadow_thickness,
        style,
        theme,
    );
    let other = window_preview(
        "Other window",
        theme.palette.border,
        style.shadow_alpha() * WindowStyle::UNFOCUSED_ALPHA,
        style.shadow_thickness * WindowStyle::UNFOCUSED_THICKNESS,
        style,
        theme,
    );
    design::card(row![focused, other].spacing(16), theme)
}

/// One preview card; the focused window gets the accent ring and full shadow.
fn window_preview<'a>(
    title: &'a str,
    ring: Color,
    alpha: f32,
    thickness: f32,
    style: &cookieshell::theme::WindowStyle,
    theme: &Theme,
) -> Element<'a, Message> {
    let fill = design::alpha(theme.palette.fg, 0.06);
    let (offset, blur) = WindowStyle::shadow_geometry(thickness, design::WINDOW_MARGIN);
    let shadow = style.shadows.then_some(Shadow {
        color: Color {
            a: alpha,
            ..Color::BLACK
        },
        offset: Vector::new(0.0, offset),
        blur_radius: blur,
    });
    let border = style.border;
    let radius = style.corner_radius;
    let titlebar = row![
        text(title)
            .size(theme.text_size(12.0))
            .color(theme.palette.fg)
            .width(Length::Fill),
        text("●")
            .size(theme.text_size(9.0))
            .color(theme.palette.muted),
    ]
    .align_y(Alignment::Center);
    let body = text("CookieShell")
        .size(theme.text_size(20.0))
        .color(design::alpha(theme.palette.fg, 0.35));
    container(column![titlebar, body].spacing(12))
        .width(Length::Fill)
        .height(96)
        .padding(14)
        .style(move |_iced| container::Style {
            background: Some(Background::Color(fill)),
            border: Border {
                color: ring,
                width: border,
                radius: radius.into(),
            },
            shadow: shadow.unwrap_or_default(),
            ..container::Style::default()
        })
        .into()
}
