//! Appearance > Shapes: hero, the 36-shape library and the corner multiplier.

use iced::widget::{button, column, container, row, scrollable, slider, stack, text, tooltip};
use iced::{Alignment, Background, Border, Element, Length};

use cookieshell::theme::Theme;
use cookieshell::theme::shape::Shape;

use crate::app::Settings;
use crate::design;
use crate::message::Message;
use crate::widgets;

/// Hero shape size in logical pixels.
const HERO: f32 = 84.0;
/// Library tile size and the shape inside it.
const TILE: f32 = 56.0;
const TILE_SHAPE: f32 = 40.0;
/// Tiles per library row.
const PER_ROW: usize = 12;

pub fn view<'a>(state: &'a Settings) -> Element<'a, Message> {
    let content = column![
        hero(state),
        library(state),
        corners(state),
        reset(&state.theme),
    ]
    .spacing(22);
    container(scrollable(content).height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// The selected shape, its name and what it affects.
fn hero<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let shape = theme.shape;
    let body = row![
        widgets::shape_view(shape, HERO, theme.palette.accent),
        column![
            text("YOUR SHAPE")
                .size(theme.text_size(11.0))
                .color(theme.palette.muted),
            text(shape.name())
                .size(theme.text_size(26.0))
                .color(theme.palette.fg),
            text("Your avatar, weather and artwork take this shape. Photos stay round inside it; initials follow the outline. 36 shapes, all drawn by the shell.")
                .size(theme.text_size(12.0))
                .color(theme.palette.muted),
        ]
        .spacing(6)
        .width(Length::Fill),
    ]
    .spacing(20)
    .align_y(Alignment::Center);
    design::card(body, theme)
}

/// The 12×3 library of selectable shapes.
fn library<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let header = column![
        text("Shape library")
            .size(theme.text_size(16.0))
            .color(theme.palette.fg),
        text("Click one to make it yours.")
            .size(theme.text_size(12.0))
            .color(theme.palette.muted),
    ]
    .spacing(2);

    let mut grid = column![].spacing(2);
    for chunk in Shape::ALL.chunks(PER_ROW) {
        let mut line = row![].spacing(2);
        for shape in chunk {
            line = line.push(tile(*shape, theme.shape == *shape, theme));
        }
        grid = grid.push(line);
    }
    design::card(column![header, grid].spacing(14), theme)
}

/// One shape tile; the selected tile gets an accent wash, ring and check.
fn tile<'a>(shape: Shape, selected: bool, theme: &'a Theme) -> Element<'a, Message> {
    let accent = theme.palette.accent;
    let border = theme.palette.border;
    let fg = theme.palette.fg;
    let color = if selected { accent } else { fg };
    let art: Element<'a, Message> = if selected {
        let check = container(
            text("✓")
                .size(theme.text_size(10.0))
                .color(theme.palette.bg),
        )
        .padding([1, 3])
        .style(move |_iced| container::Style {
            background: Some(Background::Color(accent)),
            border: Border {
                radius: 999.0.into(),
                ..Border::default()
            },
            ..container::Style::default()
        });
        stack![
            widgets::shape_view(shape, TILE_SHAPE, color),
            container(check)
                .width(TILE_SHAPE)
                .height(TILE_SHAPE)
                .align_x(Alignment::End)
                .align_y(Alignment::Start),
        ]
        .into()
    } else {
        widgets::shape_view(shape, TILE_SHAPE, color)
    };
    let tile = button(container(art).center_x(TILE).center_y(TILE))
        .padding(0)
        .width(TILE)
        .height(TILE)
        .style(move |_iced, status| {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: if selected {
                    Some(Background::Color(design::alpha(accent, 0.18)))
                } else if hovered {
                    Some(Background::Color(design::alpha(fg, 0.06)))
                } else {
                    None
                },
                border: Border {
                    color: if selected { accent } else { border },
                    width: if selected { 1.5 } else { 1.0 },
                    radius: 14.0.into(),
                },
                ..button::Style::default()
            }
        })
        .on_press(Message::ShapeSelected(shape.name().to_owned()));
    let tip = container(text(shape.name()).size(theme.text_size(12.0)).color(fg))
        .padding(6)
        .style(move |_iced| container::Style {
            background: Some(Background::Color(theme.palette.bg)),
            border: Border {
                color: border,
                width: 1.0,
                radius: theme.card_radius(6.0).into(),
            },
            ..container::Style::default()
        });
    tooltip(tile, tip, tooltip::Position::Top).into()
}

/// Slider plus the card and control previews.
fn corners<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let corners = theme.corners;
    let header = row![
        column![
            text("Corners")
                .size(theme.text_size(16.0))
                .color(theme.palette.fg),
            text("1.0 is the Material 3 look; lower is squarer")
                .size(theme.text_size(12.0))
                .color(theme.palette.muted),
        ]
        .spacing(2)
        .width(Length::Fill),
        text(format!("{corners:.2}×"))
            .size(theme.text_size(14.0))
            .color(theme.palette.fg),
        slider(0.5..=2.0, corners, Message::CornersChanged)
            .step(0.05_f32)
            .width(220),
    ]
    .spacing(16)
    .align_y(Alignment::Center);

    let previews = row![card_preview(theme), controls_preview(theme)]
        .spacing(14)
        .height(Length::Fixed(96.0));
    design::card(column![header, previews].spacing(16), theme)
}

/// A card whose radius follows the slider.
fn card_preview<'a>(theme: &'a Theme) -> Element<'a, Message> {
    let radius = theme.card_radius(18.0);
    let fg = theme.palette.fg;
    let border = theme.palette.border;
    let content = column![
        text("Card").size(theme.text_size(13.0)).color(fg),
        text("Radius follows the slider")
            .size(theme.text_size(11.0))
            .color(theme.palette.muted),
    ]
    .spacing(4);
    container(content)
        .padding(14)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_iced| container::Style {
            background: Some(Background::Color(design::alpha(fg, 0.04))),
            border: Border {
                color: border,
                width: 1.0,
                radius: radius.into(),
            },
            ..container::Style::default()
        })
        .into()
}

/// A chip and two buttons sharing the corner multiplier.
fn controls_preview<'a>(theme: &'a Theme) -> Element<'a, Message> {
    let radius = theme.card_radius(10.0);
    let fg = theme.palette.fg;
    let border = theme.palette.border;
    let chip = container(
        text("Wi-Fi · connected")
            .size(theme.text_size(11.0))
            .color(fg),
    )
    .padding([6, 12])
    .style(move |_iced| container::Style {
        background: Some(Background::Color(design::alpha(fg, 0.06))),
        border: Border {
            color: border,
            width: 1.0,
            radius: radius.into(),
        },
        ..container::Style::default()
    });
    container(
        row![
            chip,
            preview_button("Button", false, radius, theme),
            preview_button("Tonal", true, radius, theme),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding(14)
    .width(Length::Fill)
    .height(Length::Fill)
    .center_y(Length::Fill)
    .into()
}

fn preview_button<'a>(
    label: &'static str,
    filled: bool,
    radius: f32,
    theme: &'a Theme,
) -> Element<'a, Message> {
    let accent = theme.palette.accent;
    let fg = theme.palette.fg;
    let border = theme.palette.border;
    let text_color = if filled { theme.palette.bg } else { fg };
    button(text(label).size(theme.text_size(11.0)).color(text_color))
        .padding([6, 12])
        .style(move |_iced, _status| button::Style {
            background: Some(Background::Color(if filled {
                accent
            } else {
                design::alpha(fg, 0.06)
            })),
            text_color,
            border: Border {
                color: if filled { accent } else { border },
                width: 1.0,
                radius: radius.into(),
            },
            ..button::Style::default()
        })
        .into()
}

fn reset<'a>(theme: &'a Theme) -> Element<'a, Message> {
    button(
        text("Reset shapes")
            .size(theme.text_size(13.0))
            .color(theme.palette.fg),
    )
    .padding([8, 14])
    .style(design::rail_button(theme, false))
    .on_press(Message::ResetShapes)
    .into()
}
