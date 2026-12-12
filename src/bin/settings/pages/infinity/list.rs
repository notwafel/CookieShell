//! Infinity Desktop desktop list: editable rows, inline errors and add/reset.

use iced::widget::{button, column, container, row, text, text_input};
use iced::{Alignment, Element, Length};

use cookieshell::theme::Theme;

use crate::app::Settings;
use crate::design;
use crate::desktops::{self, Field, FieldError, MAX_DESKTOPS};
use crate::message::Message;

use super::section;

const NAME_WIDTH: f32 = 120.0;
const LABEL_WIDTH: f32 = 140.0;
const NUMBER_WIDTH: f32 = 70.0;

pub(super) fn card<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let mut body = column![header_row(theme)].spacing(10);
    if state.desktop_rows.is_empty() {
        body = body.push(
            text("No desktops yet.")
                .size(theme.text_size(12.0))
                .color(theme.palette.muted),
        );
    }
    for (index, row) in state.desktop_rows.iter().enumerate() {
        body = body.push(desktop_row(state, index, row));
    }
    if let Some(error) = global_errors(&state.desktop_errors) {
        body = body.push(
            text(error)
                .size(theme.text_size(11.0))
                .color(theme.palette.danger),
        );
    }
    body = body.push(add_row(state, theme));
    section(
        "Desktops",
        "Where each desktop sits on the canvas.",
        body.into(),
        theme,
    )
}

fn header_row(theme: &Theme) -> Element<'_, Message> {
    row![
        header_cell("Name", NAME_WIDTH, theme),
        header_cell("Label", LABEL_WIDTH, theme),
        header_cell("X", NUMBER_WIDTH, theme),
        header_cell("Y", NUMBER_WIDTH, theme),
        header_cell("Zoom", NUMBER_WIDTH, theme),
    ]
    .spacing(8)
    .into()
}

fn header_cell<'a>(label: &'a str, width: f32, theme: &Theme) -> Element<'a, Message> {
    container(
        text(label)
            .size(theme.text_size(11.0))
            .color(theme.palette.muted),
    )
    .width(Length::Fixed(width))
    .into()
}

fn desktop_row<'a>(
    state: &'a Settings,
    index: usize,
    row: &'a desktops::Row,
) -> Element<'a, Message> {
    let theme = &state.theme;
    let remove = button(
        text("Remove")
            .size(theme.text_size(12.0))
            .color(theme.palette.fg),
    )
    .padding([6, 10])
    .style(design::rail_button(theme, false));
    let remove = if state.desktop_rows.len() > 1 {
        remove.on_press(Message::DesktopRemove(index))
    } else {
        remove
    };
    let fields = row![
        name_field(&row.name, index, theme),
        field(&row.label, "Label", LABEL_WIDTH, index, Field::Label, theme),
        field(&row.x, "X", NUMBER_WIDTH, index, Field::X, theme),
        field(&row.y, "Y", NUMBER_WIDTH, index, Field::Y, theme),
        field(&row.zoom, "Zoom", NUMBER_WIDTH, index, Field::Zoom, theme),
        remove,
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    let mut body = column![fields].spacing(4);
    if let Some(error) = row_errors(&state.desktop_errors, index) {
        body = body.push(
            text(error)
                .size(theme.text_size(11.0))
                .color(theme.palette.danger),
        );
    }
    body.into()
}

fn name_field<'a>(value: &'a str, index: usize, theme: &'a Theme) -> Element<'a, Message> {
    text_input("Name", value)
        .on_input(move |name| Message::DesktopRename(index, name))
        .style(design::input(theme))
        .padding(6)
        .size(theme.text_size(13.0))
        .width(Length::Fixed(NAME_WIDTH))
        .into()
}

fn field<'a>(
    value: &'a str,
    placeholder: &'a str,
    width: f32,
    index: usize,
    kind: Field,
    theme: &'a Theme,
) -> Element<'a, Message> {
    text_input(placeholder, value)
        .on_input(move |text| Message::DesktopField(index, kind, text))
        .style(design::input(theme))
        .padding(6)
        .size(theme.text_size(13.0))
        .width(Length::Fixed(width))
        .into()
}

fn row_errors(errors: &[FieldError], index: usize) -> Option<String> {
    let found: Vec<String> = errors
        .iter()
        .filter(|error| error.index == Some(index))
        .map(|error| format!("{}: {}", error.field.label(), error.message))
        .collect();
    (!found.is_empty()).then(|| found.join(" · "))
}

fn global_errors(errors: &[FieldError]) -> Option<String> {
    let found: Vec<&str> = errors
        .iter()
        .filter(|error| error.index.is_none())
        .map(|error| error.message)
        .collect();
    (!found.is_empty()).then(|| found.join(" · "))
}

fn add_row<'a>(state: &'a Settings, theme: &'a Theme) -> Element<'a, Message> {
    let count = text(format!("{} of {}", state.desktop_rows.len(), MAX_DESKTOPS))
        .size(theme.text_size(11.0))
        .color(theme.palette.muted)
        .width(Length::Fill);
    let add = button(
        text("Add desktop")
            .size(theme.text_size(12.0))
            .color(theme.palette.fg),
    )
    .padding([6, 12])
    .style(design::rail_button(theme, false));
    let add = if state.desktop_rows.len() < MAX_DESKTOPS {
        add.on_press(Message::DesktopAdd)
    } else {
        add
    };
    row![count, add]
        .spacing(16)
        .align_y(Alignment::Center)
        .into()
}
