//! Font picker overlay: search field plus a list drawn in each family.

use iced::font::Weight;
use iced::widget::{
    button, column, container, mouse_area, row, scrollable, space, stack, text, text_input,
};
use iced::{Alignment, Background, Border, Color, Element, Length};

use cookieshell::theme::{FontKind, Theme, font_for};

use crate::design;
use crate::message::Message;

/// Rows rendered at once; a long font list stays cheap to lay out.
const MAX_ROWS: usize = 100;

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

/// Whether `family` is the row's current pick.
pub fn is_selected(family: &str, current: &str) -> bool {
    let current = current.trim();
    !current.is_empty() && family.eq_ignore_ascii_case(current)
}

/// Move the current family to the top, so it is visible without scrolling.
pub fn ordered<'a>(matches: Vec<&'a str>, current: &str) -> Vec<&'a str> {
    let mut matches = matches;
    if let Some(index) = matches
        .iter()
        .position(|family| is_selected(family, current))
    {
        let selected = matches.remove(index);
        matches.insert(0, selected);
    }
    matches
}

/// Dimmed backdrop plus the picker card.
pub fn modal<'a>(
    state: &'a FontPickerState,
    families: &'a [String],
    current: &str,
    theme: &'a Theme,
) -> Element<'a, Message> {
    let matches = ordered(filtered(families, &state.search), current);
    let hidden = matches.len().saturating_sub(MAX_ROWS);
    let mut list = column![].spacing(2);
    if matches.is_empty() {
        list = list.push(
            text("No matching families")
                .size(13.0)
                .color(theme.palette.muted),
        );
    }
    for family in matches.into_iter().take(MAX_ROWS) {
        let selected = is_selected(family, current);
        let color = if selected {
            theme.palette.accent
        } else {
            theme.palette.fg
        };
        let label = row![
            text(family)
                .size(14.0)
                .font(font_for(family, Weight::Normal))
                .color(color)
                .width(Length::Fill),
            text(if selected { "✓" } else { "" })
                .size(14.0)
                .color(theme.palette.accent),
        ]
        .align_y(Alignment::Center);
        list = list.push(
            button(label)
                .padding([8, 10])
                .width(Length::Fill)
                .style(row_style(theme, selected))
                .on_press(Message::FontPicked(family.to_owned())),
        );
    }
    if hidden > 0 {
        list = list.push(
            text(format!("…and {hidden} more, type to narrow"))
                .size(12.0)
                .color(theme.palette.muted),
        );
    }

    let title = row![
        text(format!("Choose a font for {}", state.kind.label()))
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

/// Row button: accent tint and border when selected, faint hover otherwise.
fn row_style(
    theme: &Theme,
    selected: bool,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let accent = theme.palette.accent;
    let fg = theme.palette.fg;
    move |_iced, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: if selected {
                Some(Background::Color(design::alpha(accent, 0.16)))
            } else if hovered {
                Some(Background::Color(design::alpha(fg, 0.06)))
            } else {
                None
            },
            text_color: if selected { accent } else { fg },
            border: Border {
                color: if selected { accent } else { Color::TRANSPARENT },
                width: 1.0,
                radius: 10.0.into(),
            },
            ..button::Style::default()
        }
    }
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

    #[test]
    fn picker_marks_the_current_family_case_insensitively() {
        assert!(is_selected("Inter", "inter"));
        assert!(is_selected("Inter", " Inter "));
        assert!(!is_selected("Inter", "Fira Sans"));
        assert!(!is_selected("Inter", "  "));
    }

    #[test]
    fn picker_puts_the_current_family_first() {
        let families = families();
        let matches = ordered(filtered(&families, ""), "Fira Sans");
        assert_eq!(matches.first().copied(), Some("Fira Sans"));
        assert_eq!(matches.len(), 3);
    }
}
