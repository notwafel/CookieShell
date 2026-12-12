//! Design tokens and widget styles for the settings window.

use iced::widget::{button, container, text, text_input};
use iced::{Background, Border, Color, Element, Length, Shadow, Vector};

use cookieshell::theme::Theme;

/// Window margin; shadows draw in this gap.
pub const WINDOW_MARGIN: f32 = 16.0;
/// Radius of the full-window card.
pub const WINDOW_RADIUS: f32 = 28.0;
/// Rail width in logical pixels.
pub const RAIL_WIDTH: f32 = 84.0;
/// Maximum width of page content.
pub const CONTENT_MAX_WIDTH: f32 = 760.0;
/// Inner padding of the page body.
pub const PAGE_PADDING: f32 = 28.0;
/// Radius shared by cards and buttons.
pub const CARD_RADIUS: f32 = 18.0;

/// The same color with a different alpha.
pub fn alpha(color: Color, a: f32) -> Color {
    Color { a, ..color }
}

/// Full-window card drawn over the transparent window surface.
pub fn window_card<'a, M: 'a>(content: impl Into<Element<'a, M>>, theme: &Theme) -> Element<'a, M> {
    let background = theme.palette.bg;
    let border = theme.palette.border;
    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_theme| container::Style {
            background: Some(Background::Color(background)),
            border: Border {
                color: border,
                width: 1.0,
                radius: WINDOW_RADIUS.into(),
            },
            shadow: Shadow {
                color: Color {
                    a: 0.35,
                    ..Color::BLACK
                },
                offset: Vector::new(0.0, 12.0),
                // Kept within the window margin so the shadow is not clipped.
                blur_radius: WINDOW_MARGIN,
            },
            ..container::Style::default()
        })
        .into()
}

/// A translucent card used inside pages.
pub fn card<'a, M: 'a>(content: impl Into<Element<'a, M>>, theme: &Theme) -> Element<'a, M> {
    let style = card_style(theme, false);
    container(content)
        .padding(18)
        .width(Length::Fill)
        .style(move |_theme| style)
        .into()
}

/// A card that acts as a button.
pub fn card_button<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    theme: &Theme,
    message: M,
) -> Element<'a, M> {
    let theme = theme.clone();
    button(container(content).padding(18).width(Length::Fill))
        .padding(0)
        .width(Length::Fill)
        .style(move |_theme, status| card_button_style(&theme, status))
        .on_press(message)
        .into()
}

/// Card background and border, brighter on hover.
fn card_style(theme: &Theme, hovered: bool) -> container::Style {
    let fill = if hovered { 0.08 } else { 0.04 };
    container::Style {
        background: Some(Background::Color(alpha(theme.palette.fg, fill))),
        border: Border {
            color: theme.palette.border,
            width: 1.0,
            radius: CARD_RADIUS.into(),
        },
        text_color: Some(theme.palette.fg),
        ..container::Style::default()
    }
}

fn card_button_style(theme: &Theme, status: button::Status) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let fill = if hovered { 0.08 } else { 0.04 };
    button::Style {
        background: Some(Background::Color(alpha(theme.palette.fg, fill))),
        text_color: theme.palette.fg,
        border: Border {
            color: theme.palette.border,
            width: 1.0,
            radius: CARD_RADIUS.into(),
        },
        ..button::Style::default()
    }
}

/// Rail icon button; the active page gets an accent tint.
pub fn rail_button(
    theme: &Theme,
    active: bool,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let accent = theme.palette.accent;
    let muted = theme.palette.muted;
    let hover = alpha(theme.palette.fg, 0.06);
    move |_theme, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: if active {
                Some(Background::Color(alpha(accent, 0.16)))
            } else if hovered {
                Some(Background::Color(hover))
            } else {
                None
            },
            text_color: if active { accent } else { muted },
            border: Border {
                radius: 14.0.into(),
                ..Border::default()
            },
            ..button::Style::default()
        }
    }
}

/// Transparent button for the avatar.
pub fn plain_button(_theme: &Theme) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    |_theme, _status| button::Style {
        background: None,
        text_color: Color::WHITE,
        border: Border::default(),
        ..button::Style::default()
    }
}

/// Filled accent button.
pub fn primary_button(theme: &Theme) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let accent = theme.palette.accent;
    let text = theme.palette.bg;
    move |_theme, status| {
        let pressed = matches!(status, button::Status::Pressed);
        button::Style {
            background: Some(Background::Color(if pressed {
                alpha(accent, 0.8)
            } else {
                accent
            })),
            text_color: text,
            border: Border {
                radius: 10.0.into(),
                ..Border::default()
            },
            ..button::Style::default()
        }
    }
}

/// Text input matching the cards.
pub fn input(theme: &Theme) -> impl Fn(&iced::Theme, text_input::Status) -> text_input::Style {
    let fg = theme.palette.fg;
    let muted = theme.palette.muted;
    let border = theme.palette.border;
    let accent = theme.palette.accent;
    move |_theme, _status| text_input::Style {
        background: Background::Color(alpha(fg, 0.06)),
        border: Border {
            color: border,
            width: 1.0,
            radius: 10.0.into(),
        },
        icon: muted,
        placeholder: muted,
        value: fg,
        selection: alpha(accent, 0.35),
    }
}

/// Dim layer behind the profile modal.
pub fn scrim() -> impl Fn(&iced::Theme) -> container::Style {
    |_theme| container::Style {
        background: Some(Background::Color(Color {
            a: 0.55,
            ..Color::BLACK
        })),
        ..container::Style::default()
    }
}

/// Small keycap label.
pub fn key_pill<'a, M: 'a>(label: &'a str, theme: &Theme) -> Element<'a, M> {
    let fg = theme.palette.fg;
    let border = theme.palette.border;
    container(text(label).size(12.0).font(iced::Font::MONOSPACE).color(fg))
        .padding([3, 8])
        .style(move |_theme| container::Style {
            background: Some(Background::Color(alpha(fg, 0.08))),
            border: Border {
                color: border,
                width: 1.0,
                radius: 6.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

/// A small palette color square.
pub fn swatch<'a, M: 'a>(color: Color, theme: &Theme) -> Element<'a, M> {
    let border = theme.palette.border;
    container(iced::widget::space())
        .width(18)
        .height(18)
        .style(move |_theme| container::Style {
            background: Some(Background::Color(color)),
            border: Border {
                color: border,
                width: 1.0,
                radius: 6.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

/// Page heading for pages that later tasks fill in.
pub fn page_title<'a, M: 'a>(title: &'a str, theme: &Theme) -> Element<'a, M> {
    text(title).size(30.0).color(theme.palette.fg).into()
}

/// Save error line under the page body.
pub fn footer<'a, M: 'a>(message: &'a str, theme: &Theme) -> Element<'a, M> {
    text(message).size(12.0).color(theme.palette.danger).into()
}
