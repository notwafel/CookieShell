//! Appearance > Cursors: size slider and the scanned theme cards.

use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Alignment, Background, Border, Element, Length};

use cookieshell::theme::Theme;

use crate::app::Settings;
use crate::cursors::CursorTheme;
use crate::design;
use crate::message::Message;
use crate::widgets;

/// Cards per row and card width in logical pixels.
const PER_ROW: usize = 4;
const CARD_WIDTH: f32 = 150.0;

pub fn view<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let header = column![
        text("Cursors")
            .size(theme.text_size(30.0))
            .color(theme.palette.fg),
        text("Size and theme for pointer and text cursors.")
            .size(theme.text_size(13.0))
            .color(theme.palette.muted),
    ]
    .spacing(6);
    let note = text("Applies to newly started apps. Log out to change the compositor cursor.")
        .size(theme.text_size(11.0))
        .color(theme.palette.muted);
    let mut content = column![
        header,
        size_card(state),
        themes_card(state),
        note,
        reset(theme),
    ]
    .spacing(18);
    if let Some(error) = &state.cursors_error {
        content = content.push(
            text(error)
                .size(theme.text_size(11.0))
                .color(theme.palette.danger),
        );
    }
    container(scrollable(content).height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn size_card<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let size = state.config.appearance.cursors.size;
    let row = row![
        column![
            text("Cursor size")
                .size(theme.text_size(14.0))
                .color(theme.palette.fg),
            text("16 is small, 48 is large")
                .size(theme.text_size(11.0))
                .color(theme.palette.muted),
        ]
        .spacing(2)
        .width(Length::Fill),
        text(format!("{size} px"))
            .size(theme.text_size(14.0))
            .color(theme.palette.fg),
        container(widgets::slider(
            16.0..=48.0,
            size as f32,
            1.0,
            state.config.appearance.components.slider_thickness,
            Message::CursorSize,
            theme,
        ))
        .width(240),
    ]
    .spacing(16)
    .align_y(Alignment::Center);
    design::card(row, theme)
}

fn themes_card<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let header = column![
        text("Cursor theme")
            .size(theme.text_size(16.0))
            .color(theme.palette.fg),
        text("From ~/.icons, ~/.local/share/icons, /usr/share/icons and $XDG_DATA_DIRS/icons; the list refreshes when this tab opens.")
            .size(theme.text_size(12.0))
            .color(theme.palette.muted),
    ]
    .spacing(2);
    let mut grid = column![].spacing(10);
    for chunk in state.cursor_themes.chunks(PER_ROW) {
        let mut line = row![].spacing(10);
        for entry in chunk {
            let selected = state.config.appearance.cursors.theme == entry.theme;
            line = line.push(theme_card(entry, selected, theme));
        }
        grid = grid.push(line);
    }
    design::card(column![header, grid].spacing(14), theme)
}

fn theme_card<'a>(
    entry: &'a CursorTheme,
    selected: bool,
    theme: &'a Theme,
) -> Element<'a, Message> {
    let accent = theme.palette.accent;
    let border = theme.palette.border;
    let fg = theme.palette.fg;
    let ring = if selected { accent } else { border };
    let width = if selected { 2.0 } else { 1.0 };
    let body = row![
        text("➤").size(theme.text_size(16.0)).color(if selected {
            accent
        } else {
            theme.palette.muted
        }),
        text(&entry.name)
            .size(theme.text_size(12.0))
            .color(fg)
            .width(Length::Fill),
        text(if selected { "✓" } else { "" })
            .size(theme.text_size(11.0))
            .color(accent),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    button(container(body).padding([10, 12]).width(CARD_WIDTH))
        .padding(0)
        .style(move |_iced, _status| button::Style {
            background: Some(Background::Color(design::alpha(
                if selected { accent } else { fg },
                if selected { 0.12 } else { 0.04 },
            ))),
            border: Border {
                color: ring,
                width,
                radius: 12.0.into(),
            },
            ..button::Style::default()
        })
        .on_press(Message::CursorThemeSelected(entry.theme.clone()))
        .into()
}

fn reset<'a>(theme: &'a Theme) -> Element<'a, Message> {
    button(
        text("Reset cursors")
            .size(theme.text_size(13.0))
            .color(theme.palette.fg),
    )
    .padding([8, 14])
    .style(design::rail_button(theme, false))
    .on_press(Message::ResetCursors)
    .into()
}
