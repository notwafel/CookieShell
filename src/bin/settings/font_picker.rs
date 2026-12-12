//! Font picker overlay: search field plus a list drawn in each family.

use iced::font::Weight;
use iced::widget::{
    button, column, container, mouse_area, row, scrollable, space, stack, text, text_input,
};
use iced::{Alignment, Background, Border, Element, Length};

use cookieshell::theme::{FontKind, Theme, font_for};

use crate::design;
use crate::message::Message;

/// Open picker: which kind is being chosen and the search text.
#[derive(Debug, Clone)]
pub struct FontPickerState {
    pub kind: FontKind,
    pub search: String,
}

impl FontPickerState {
    pub fn new(kind: FontKind) -> Self {
        Self {
            kind,
            search: String::new(),
        }
    }
}

/// Families matching `search`, case-insensitively; an empty query keeps all.
pub fn filtered<'a>(families: &'a [String], search: &str) -> Vec<&'a str> {
    let needle = search.trim().to_lowercase();
    families
        .iter()
        .map(String::as_str)
        .filter(|family| needle.is_empty() || family.to_lowercase().contains(&needle))
        .collect()
}

/// Dimmed backdrop plus the picker card.
pub fn modal<'a>(
    state: &'a FontPickerState,
    families: &'a [String],
    theme: &'a Theme,
) -> Element<'a, Message> {
    let matches = filtered(families, &state.search);
    let mut list = column![].spacing(2);
    if matches.is_empty() {
        list = list.push(
            text("No matching families")
                .size(13.0)
                .color(theme.palette.muted),
        );
    }
    for family in matches {
        let label = text(family)
            .size(14.0)
            .font(font_for(family, Weight::Normal))
            .color(theme.palette.fg);
        list = list.push(
            button(label)
                .padding([8, 10])
                .width(Length::Fill)
                .style(design::rail_button(theme, false))
                .on_press(Message::FontPicked(family.to_owned())),
        );
    }

    let title = row![
        text("Choose a font")
            .size(18.0)
            .color(theme.palette.fg)
            .width(Length::Fill),
        button(text("×").size(16.0).color(theme.palette.muted))
            .padding([2, 8])
            .style(design::plain_button(theme))
            .on_press(Message::CloseFontPicker),
    ]
    .align_y(Alignment::Center);
    let search = text_input("Search families", &state.search)
        .on_input(Message::FontPickerSearch)
        .style(design::input(theme))
        .padding(8);

    let fill = theme.palette.fg;
    let border = theme.palette.border;
    let card = container(column![title, search, scrollable(list).height(Length::Fill)].spacing(12))
        .padding(20)
        .width(420)
        .height(480)
        .style(move |_theme| container::Style {
            background: Some(Background::Color(design::alpha(fill, 0.04))),
            border: Border {
                color: border,
                width: 1.0,
                radius: 22.0.into(),
            },
            ..container::Style::default()
        });
    let backdrop = mouse_area(
        container(space())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(design::scrim()),
    )
    .on_press(Message::CloseFontPicker);
    // The card swallows its own clicks, so only the backdrop closes the picker.
    let card = mouse_area(card).on_press(Message::Noop);

    stack![
        backdrop,
        container(card)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .width(Length::Fill)
            .height(Length::Fill)
    ]
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn families() -> Vec<String> {
        vec![
            "Inter".to_owned(),
            "JetBrainsMono Nerd Font".to_owned(),
            "Fira Sans".to_owned(),
        ]
    }

    #[test]
    fn picker_filters_case_insensitively() {
        assert_eq!(filtered(&families(), "MONO"), ["JetBrainsMono Nerd Font"]);
    }

    #[test]
    fn picker_keeps_everything_for_an_empty_query() {
        assert_eq!(filtered(&families(), "  "), families());
    }

    #[test]
    fn picker_reports_no_matches() {
        assert!(filtered(&families(), "zzz").is_empty());
    }
}
