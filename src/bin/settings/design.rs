//! Design tokens and widget styles for the settings window.

use iced::widget::{button, container, text, text_input};
use iced::{Background, Border, Color, Element, Length, Shadow, Vector};

use cookieshell::theme::{Theme, WindowStyle};

/// Window margin; shadows draw in this gap.
pub const WINDOW_MARGIN: f32 = 16.0;
/// Rail width in logical pixels.
pub const RAIL_WIDTH: f32 = 84.0;
/// Maximum width of page content.
pub const CONTENT_MAX_WIDTH: f32 = 760.0;
/// Inner padding of the page body.
pub const PAGE_PADDING: f32 = 28.0;

/// The same color with a different alpha.
pub fn alpha(color: Color, a: f32) -> Color {
    Color { a, ..color }
}

/// Full-window card drawn over the transparent window surface.
pub fn window_card<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    theme: &'a Theme,
) -> Element<'a, M> {
    let background = theme.palette.bg;
    // The settings window is the focused window, so its frame uses the accent
    // ring, like the "Focused window" preview.
    let border = theme.palette.accent;
    let style = &theme.window_style;
    // Window radius is its own setting, not the Shapes corner multiplier, so
    // this frame bypasses `card_radius()`.
    let radius = style.corner_radius;
    let alpha = if style.shadows {
        style.shadow_alpha()
    } else {
        0.0
    };
    let (offset, blur) = WindowStyle::shadow_geometry(style.shadow_thickness, WINDOW_MARGIN);
    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_theme| container::Style {
            background: Some(Background::Color(background)),
            border: Border {
                color: border,
                width: style.border,
                radius: radius.into(),
            },
            shadow: Shadow {
                color: Color {
                    a: alpha,
                    ..Color::BLACK
                },
                offset: Vector::new(0.0, offset),
                blur_radius: blur,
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
            radius: theme.card_radius(18.0).into(),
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
            radius: theme.card_radius(18.0).into(),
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
    let radius = theme.card_radius(14.0);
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
                radius: radius.into(),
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
    let radius = theme.card_radius(10.0);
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
                radius: radius.into(),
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
    let radius = theme.card_radius(10.0);
    move |_theme, _status| text_input::Style {
        background: Background::Color(alpha(fg, 0.06)),
        border: Border {
            color: border,
            width: 1.0,
            radius: radius.into(),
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
    let radius = theme.card_radius(6.0);
    container(text(label).size(12.0).font(iced::Font::MONOSPACE).color(fg))
        .padding([3, 8])
        .style(move |_theme| container::Style {
            background: Some(Background::Color(alpha(fg, 0.08))),
            border: Border {
                color: border,
                width: 1.0,
                radius: radius.into(),
            },
            ..container::Style::default()
        })
        .into()
}

/// A small palette color square.
pub fn swatch<'a, M: 'a>(color: Color, theme: &Theme) -> Element<'a, M> {
    let border = theme.palette.border;
    let radius = theme.card_radius(6.0);
    container(iced::widget::space())
        .width(18)
        .height(18)
        .style(move |_theme| container::Style {
            background: Some(Background::Color(color)),
            border: Border {
                color: border,
                width: 1.0,
                radius: radius.into(),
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
