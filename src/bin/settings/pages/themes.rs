//! Appearance > Themes: the Dynamic card and the 40 fixed palettes.

use iced::widget::{button, column, container, row, scrollable, space, text, text_input};
use iced::{Alignment, Background, Border, Color, Element, Length};

use cookieshell::theme::{DANGER, Palette, Theme, palette, parse_color};

use crate::app::Settings;
use crate::design;
use crate::home;
use crate::message::Message;

/// Card size in logical pixels.
const CARD_WIDTH: f32 = 150.0;
const CARD_HEIGHT: f32 = 64.0;
/// Cards per row of the twelve-column grid; each card spans three columns.
const PER_ROW: usize = 4;
const DYNAMIC: &str = "dynamic";

pub fn view<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let header = column![
        text("Colors").size(30.0).color(theme.palette.fg),
        text("Fixed palettes, the same on every wallpaper.")
            .size(13.0)
            .color(theme.palette.muted),
    ]
    .spacing(6);

    let mut grid = column![].spacing(14);
    for chunk in palette::ALL.chunks(PER_ROW) {
        let mut line = row![].spacing(14);
        for named in chunk {
            let selected = selected(state, named.name);
            line = line.push(palette_card(named, selected, theme));
        }
        grid = grid.push(line);
    }

    let body = column![
        header,
        dynamic_card(state),
        scrollable(grid).height(Length::Fill)
    ]
    .spacing(22);
    container(body)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Whether `name` is the palette stored in the config.
fn selected(state: &Settings, name: &str) -> bool {
    state
        .config
        .appearance
        .colors
        .palette
        .trim()
        .eq_ignore_ascii_case(name)
}

/// One fixed palette: background with an accent and a foreground strip, the
/// name underneath. A selected card gets an accent ring and a check.
fn palette_card<'a>(
    named: &'static palette::Named,
    selected: bool,
    theme: &'a Theme,
) -> Element<'a, Message> {
    let accent = parse_color(named.accent).unwrap_or(theme.palette.accent);
    let background = parse_color(named.background).unwrap_or(theme.palette.bg);
    let foreground = parse_color(named.foreground).unwrap_or(theme.palette.fg);
    let border = parse_color(named.border).unwrap_or(theme.palette.border);
    let muted = theme.palette.muted;
    let ring = if selected { accent } else { border };
    let width = if selected { 2.0 } else { 1.0 };

    let swatch = container(
        column![
            strip(accent, 8.0),
            strip(foreground, 6.0),
            space().height(Length::Fill),
        ]
        .spacing(6),
    )
    .padding(8)
    .width(CARD_WIDTH)
    .height(CARD_HEIGHT)
    .style(move |_theme| container::Style {
        background: Some(Background::Color(background)),
        border: Border {
            color: ring,
            width,
            radius: 12.0.into(),
        },
        ..container::Style::default()
    });

    let label = row![
        text(home::palette_label(named.name))
            .size(13.0)
            .color(muted),
        text(if selected { "✓" } else { "" })
            .size(13.0)
            .color(accent),
    ]
    .spacing(4);

    let hover = design::alpha(theme.palette.fg, 0.05);
    button(column![swatch, label].spacing(6))
        .padding(0)
        .width(CARD_WIDTH)
        .style(move |_iced, status| button::Style {
            background: matches!(status, button::Status::Hovered)
                .then_some(Background::Color(hover)),
            border: Border::default(),
            ..button::Style::default()
        })
        .on_press(Message::PaletteSelected(named.name.to_owned()))
        .into()
}

/// A full-width strip in a palette color.
fn strip<'a>(color: Color, height: f32) -> Element<'a, Message> {
    container(space())
        .width(Length::Fill)
        .height(height)
        .style(move |_theme| container::Style {
            background: Some(Background::Color(color)),
            border: Border {
                radius: 4.0.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

/// The Dynamic card: the sampled preview, a select button and the path.
fn dynamic_card<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let selected = selected(state, DYNAMIC);
    let preview = preview_palette(state.dynamic.as_ref());
    let half = |color: Color, portion: u16| {
        container(space())
            .width(Length::FillPortion(portion))
            .height(32)
            .style(move |_theme| container::Style {
                background: Some(Background::Color(color)),
                border: Border {
                    radius: 6.0.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            })
    };
    let swatch = row![half(preview.bg, 3), half(preview.accent, 2)]
        .spacing(2)
        .width(120)
        .height(32);

    let header = row![
        column![
            text("Dynamic").size(16.0).color(theme.palette.fg),
            text("From your wallpaper")
                .size(12.0)
                .color(theme.palette.muted),
        ]
        .spacing(2)
        .width(Length::Fill),
        swatch,
        button(text(if selected { "Selected" } else { "Use" }).size(13.0))
            .padding([6, 14])
            .style(design::primary_button(theme))
            .on_press(Message::PaletteSelected(DYNAMIC.to_owned())),
    ]
    .spacing(16)
    .align_y(Alignment::Center);

    let input = text_input(
        "Path to wallpaper",
        &state.config.appearance.colors.wallpaper,
    )
    .on_input(Message::WallpaperChanged)
    .on_submit(Message::CommitWallpaper)
    .style(design::input(theme))
    .padding(8);

    let mut card = column![header, input].spacing(12);
    if let Some(error) = &state.dynamic_error {
        card = card.push(text(error).size(12.0).color(theme.palette.danger));
    }
    design::card(card, theme)
}

/// Colors for the Dynamic preview: the sampled wallpaper palette, or the gray
/// default when sampling failed.
fn preview_palette(cached: Option<&Palette>) -> Palette {
    cached.cloned().unwrap_or_else(gray_palette)
}

fn gray_palette() -> Palette {
    Palette {
        bg: parse_color(palette::GRAY.background).unwrap_or(Color::BLACK),
        fg: parse_color(palette::GRAY.foreground).unwrap_or(Color::BLACK),
        muted: parse_color(palette::GRAY.muted).unwrap_or(Color::BLACK),
        accent: parse_color(palette::GRAY.accent).unwrap_or(Color::BLACK),
        border: parse_color(palette::GRAY.border).unwrap_or(Color::BLACK),
        danger: parse_color(DANGER).unwrap_or(Color::BLACK),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Palette {
        Palette {
            bg: Color::BLACK,
            fg: Color::WHITE,
            muted: Color::WHITE,
            accent: parse_color("#3366ff").expect("sample accent"),
            border: Color::WHITE,
            danger: Color::WHITE,
        }
    }

    #[test]
    fn the_preview_uses_the_sample_and_falls_back_to_gray() {
        let palette = sample();
        assert_eq!(preview_palette(Some(&palette)), palette);
        let gray = preview_palette(None);
        assert_eq!(
            gray.accent,
            parse_color(cookieshell::theme::DEFAULT_ACCENT).expect("gray accent")
        );
        assert_eq!(gray.bg, parse_color("#1c1c1edd").expect("gray bg"));
    }
}
