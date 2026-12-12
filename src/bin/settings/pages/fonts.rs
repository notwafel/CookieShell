//! Appearance > Fonts: text scale, switches and the six family pickers.

use iced::font::Weight;
use iced::widget::{button, column, container, row, slider, text, toggler};
use iced::{Alignment, Element, Length};

use cookieshell::theme::{FontKind, Theme, font_for};
use cookieshell::widgets::icon;

use crate::app::Settings;
use crate::design;
use crate::message::Message;

/// Which switch a [`Message::FontsToggle`] flips.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontToggle {
    EmphasizedHeadings,
    RoundedLetters,
}

/// One picker row: kind, labels, sample text and its size.
struct Row {
    kind: FontKind,
    label: &'static str,
    description: &'static str,
    preview: &'static str,
    size: f32,
}

const ROWS: [Row; 6] = [
    Row {
        kind: FontKind::Title,
        label: "Titles",
        description: "Headlines and buttons",
        preview: "Make it yours",
        size: 22.0,
    },
    Row {
        kind: FontKind::Text,
        label: "Text",
        description: "Every other label",
        preview: "The quick brown fox jumps over the lazy dog",
        size: 15.0,
    },
    Row {
        kind: FontKind::Description,
        label: "Descriptions",
        description: "Secondary, quieter text",
        preview: "Lower is more see-through. Blur sits behind it.",
        size: 13.0,
    },
    Row {
        kind: FontKind::Number,
        label: "Numbers",
        description: "Clock, battery and stats",
        preview: "12:45 · 98% · 3.14",
        size: 15.0,
    },
    Row {
        kind: FontKind::Monospace,
        label: "Monospace",
        description: "Terminal and code",
        preview: "~/cookieshell $ msg reload",
        size: 14.0,
    },
    Row {
        kind: FontKind::Icon,
        label: "Icon font",
        description: "Glyphs and symbols",
        preview: "",
        size: 16.0,
    },
];

/// Row icons, in the same order as [`ROWS`].
const ICONS: [&[u8]; 6] = [
    include_bytes!("../../../../assets/icons/home.svg"),
    include_bytes!("../../../../assets/icons/appearance.svg"),
    include_bytes!("../../../../assets/icons/desktop.svg"),
    include_bytes!("../../../../assets/icons/image.svg"),
    include_bytes!("../../../../assets/icons/volume.svg"),
    include_bytes!("../../../../assets/icons/user.svg"),
];

pub fn view<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let mut header = column![
        text("Text").size(30.0).color(theme.palette.fg),
        text("Size and weight of every label in Settings.")
            .size(13.0)
            .color(theme.palette.muted),
    ]
    .spacing(6);
    if state.fonts.loaded && state.fonts.fallback {
        header = header.push(
            text("fc-list unavailable; showing defaults")
                .size(11.0)
                .color(theme.palette.muted),
        );
    }

    let mut rows = column![].spacing(16);
    for row in &ROWS {
        rows = rows.push(font_row(state, row));
    }

    let reset = button(text("Reset fonts").size(13.0).color(theme.palette.fg))
        .padding([8, 14])
        .style(design::rail_button(theme, false))
        .on_press(Message::ResetFonts);

    container(column![header, size_card(state), design::card(rows, theme), reset].spacing(22))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Text scale slider plus the two switches.
fn size_card<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let percent = state.config.appearance.fonts.size_percent;
    let slider_row = row![
        column![
            text("Text size").size(14.0).color(theme.palette.fg),
            text("Every label scales with this.")
                .size(11.0)
                .color(theme.palette.muted),
        ]
        .spacing(2)
        .width(Length::Fill),
        text(format!("{percent}%"))
            .size(14.0)
            .color(theme.palette.fg),
        slider(80.0..=140.0, percent as f32, Message::FontsSizeChanged)
            .step(5.0_f32)
            .on_release(Message::CommitFontSize)
            .width(220),
    ]
    .spacing(16)
    .align_y(Alignment::Center);

    let mut body = column![slider_row].spacing(18);
    body = body.push(toggle_row(
        "Emphasized headings",
        "Titles and headlines one step heavier",
        state.config.appearance.fonts.emphasized_headings,
        FontToggle::EmphasizedHeadings,
        theme,
    ));
    body = body.push(toggle_row(
        "Rounded letters",
        "Soft, round stroke ends; uses a rounded family when one is installed",
        state.config.appearance.fonts.rounded_letters,
        FontToggle::RoundedLetters,
        theme,
    ));
    if state.config.appearance.fonts.rounded_letters
        && crate::fonts::rounded_family(&state.fonts.families).is_none()
    {
        body = body.push(
            text("No rounded family installed")
                .size(11.0)
                .color(theme.palette.danger),
        );
    }
    design::card(body, theme)
}

fn toggle_row<'a>(
    label: &'static str,
    description: &'static str,
    checked: bool,
    toggle: FontToggle,
    theme: &Theme,
) -> Element<'a, Message> {
    row![
        column![
            text(label).size(14.0).color(theme.palette.fg),
            text(description).size(11.0).color(theme.palette.muted),
        ]
        .spacing(2)
        .width(Length::Fill),
        toggler(checked)
            .on_toggle(move |value| Message::FontsToggle(toggle, value))
            .text_size(14.0),
    ]
    .spacing(16)
    .align_y(Alignment::Center)
    .into()
}

/// Icon, labels, live preview and the family button for one row.
fn font_row<'a>(state: &'a Settings, row: &'a Row) -> Element<'a, Message> {
    let theme = &state.theme;
    let family = row.kind.family(&theme.fonts).to_owned();
    row![
        icon::icon(icon_bytes(row.kind), 18.0, theme.palette.muted),
        column![
            text(row.label).size(14.0).color(theme.palette.fg),
            text(row.description).size(11.0).color(theme.palette.muted),
        ]
        .spacing(2)
        .width(170),
        container(preview(state, row)).width(Length::Fill),
        button(text(family).size(12.0).color(theme.palette.fg))
            .padding([6, 12])
            .style(design::rail_button(theme, false))
            .on_press(Message::OpenFontPicker(row.kind)),
    ]
    .spacing(14)
    .align_y(Alignment::Center)
    .into()
}

fn icon_bytes(kind: FontKind) -> &'static [u8] {
    let index = match kind {
        FontKind::Title => 0,
        FontKind::Text => 1,
        FontKind::Description => 2,
        FontKind::Number => 3,
        FontKind::Monospace => 4,
        FontKind::Icon => 5,
    };
    ICONS[index]
}

/// Sample text in the configured (or rounded) family.
fn preview<'a>(state: &'a Settings, row: &Row) -> Element<'a, Message> {
    if row.kind == FontKind::Icon {
        return icon_preview(state);
    }
    let theme = &state.theme;
    let family = rounded(state, row.kind).unwrap_or_else(|| row.kind.family(&theme.fonts));
    let weight = if row.kind == FontKind::Title && theme.fonts.emphasized_headings {
        Weight::Semibold
    } else {
        Weight::Normal
    };
    text(row.preview)
        .size(theme.text_size(row.size))
        .font(font_for(family, weight))
        .color(theme.palette.fg)
        .into()
}

/// Four embedded icons plus three glyphs from the icon font.
fn icon_preview<'a>(state: &'a Settings) -> Element<'a, Message> {
    let color = state.theme.palette.fg;
    let font = font_for(&state.theme.fonts.icons, Weight::Normal);
    let mut preview = row![].spacing(10).align_y(Alignment::Center);
    for bytes in ICONS[..4].iter().copied() {
        preview = preview.push(icon::icon(bytes, 18.0, color));
    }
    for glyph in ["☀", "★", "☾"] {
        preview = preview.push(text(glyph).size(16.0).font(font).color(color));
    }
    preview.into()
}

/// The rounded family when the switch is on; monospace and icons keep theirs.
fn rounded(state: &Settings, kind: FontKind) -> Option<&str> {
    if !state.theme.fonts.rounded_letters || matches!(kind, FontKind::Monospace | FontKind::Icon) {
        return None;
    }
    crate::fonts::rounded_family(&state.fonts.families)
}
