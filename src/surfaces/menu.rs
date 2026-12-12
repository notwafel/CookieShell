//! Generic menu body shared by the power, volume, island and tray menus.
//!
//! One renderer for every menu surface: a header, an optional volume slider
//! and a list of rows. Task 17 maps tray rows into [`MenuEntry`].

use iced::widget::button::Status;
use iced::widget::{Space, button, column, container, text};
use iced::{Background, Border, Color, Element, Length};

use crate::app::{App, Message};
use crate::theme::{FontKind, Theme};
use crate::widgets::slider;

/// Menu surface width in logical pixels.
pub const WIDTH: u16 = 280;
/// Height of one menu row.
pub const ROW_HEIGHT: u16 = 36;
/// Height of one separator row.
pub const SEPARATOR_HEIGHT: u16 = 9;
/// Height of the optional header.
pub const HEADER_HEIGHT: u16 = 48;
/// Vertical padding, both sides together.
pub const PADDING: u16 = 24;
/// Height of the optional volume slider row.
pub const SLIDER_HEIGHT: u16 = 36;

/// Which menu is open; drives which entries to rebuild after a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MenuKind {
    #[default]
    Power,
    Volume,
    Island,
    /// One tray item's DBusMenu.
    Tray,
    /// The tray overflow list.
    TrayList,
}

/// One row of a menu.
#[derive(Debug, Clone)]
pub struct MenuEntry {
    pub label: String,
    pub enabled: bool,
    pub danger: bool,
    pub separator: bool,
    /// Extra left indent for flattened submenu rows.
    pub indent: u8,
    pub on_press: Option<Message>,
}

impl MenuEntry {
    /// A clickable row; `None` makes it a disabled label.
    pub fn row(label: impl Into<String>, on_press: Option<Message>) -> Self {
        Self {
            label: label.into(),
            enabled: on_press.is_some(),
            danger: false,
            separator: false,
            indent: 0,
            on_press,
        }
    }

    /// A horizontal separator.
    pub fn separator() -> Self {
        Self {
            label: String::new(),
            enabled: false,
            danger: false,
            separator: true,
            indent: 0,
            on_press: None,
        }
    }

    /// Color this row as destructive.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }
}

/// Everything the open menu surface shows.
#[derive(Debug, Clone, Default)]
pub struct MenuState {
    pub open: bool,
    pub kind: MenuKind,
    pub header: Option<(String, String)>,
    /// Icon shown before the header text, for tray menus.
    pub icon: Option<crate::services::tray::Icon>,
    pub entries: Vec<MenuEntry>,
    /// Volume percent when this menu hosts the volume slider.
    pub slider: Option<u8>,
}

/// Surface height for an entry set; pure so it is testable without a surface.
pub fn menu_height(entries: &[MenuEntry], has_header: bool) -> u16 {
    let rows: u16 = entries
        .iter()
        .map(|entry| {
            if entry.separator {
                SEPARATOR_HEIGHT
            } else {
                ROW_HEIGHT
            }
        })
        .sum();
    PADDING + if has_header { HEADER_HEIGHT } else { 0 } + rows
}

/// Height of the whole menu, including the optional slider row.
pub fn surface_height(state: &MenuState) -> u16 {
    let base = menu_height(&state.entries, state.header.is_some());
    if state.slider.is_some() {
        base + SLIDER_HEIGHT
    } else {
        base
    }
}

/// The menu surface view: state plus the optional volume slider.
pub fn surface(app: &App) -> Element<'_, Message> {
    let theme = &app.theme;
    let header = app
        .menu
        .header
        .as_ref()
        .map(|(title, subtitle)| (title.as_str(), subtitle.as_str()));
    let slider = app.menu.slider.map(|_| {
        let value = app.volume_preview.or(app.menu.slider).unwrap_or(0);
        slider::slider(value, Message::VolumePreview, Message::VolumeSet, theme)
    });
    body(
        &app.menu.entries,
        header,
        app.menu.icon.as_ref(),
        slider,
        theme,
    )
}

/// The reusable body: header, then rows. Task 17 calls this with tray rows.
pub fn view<'a>(
    entries: &'a [MenuEntry],
    header: Option<(&'a str, &'a str)>,
    theme: &'a Theme,
) -> Element<'a, Message> {
    body(entries, header, None, None, theme)
}

fn body<'a>(
    entries: &'a [MenuEntry],
    header: Option<(&'a str, &'a str)>,
    icon: Option<&'a crate::services::tray::Icon>,
    slider: Option<Element<'a, Message>>,
    theme: &'a Theme,
) -> Element<'a, Message> {
    let mut content = column![].width(Length::Fill).spacing(0);

    if let Some((title, subtitle)) = header {
        content = content.push(super::menu_header::view(title, subtitle, icon, theme));
    }
    if let Some(slider) = slider {
        content = content.push(slider);
    }
    for entry in entries {
        content = content.push(entry_view(entry, theme));
    }

    let inset = super::shadow_margin(theme);
    let gutter = iced::Padding::new(f32::from(inset)).top(0.0);
    let surface = container(content)
        .padding(PADDING / 2)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| {
            super::surface_style(
                theme,
                theme.window_style.shell_panels,
                super::SHADOW_MARGIN as f32,
            )
        });

    container(surface)
        .padding(gutter)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn entry_view<'a>(entry: &'a MenuEntry, theme: &'a Theme) -> Element<'a, Message> {
    if entry.separator {
        return container(
            container(Space::new())
                .width(Length::Fill)
                .height(Length::Fixed(1.0))
                .style(move |_| container::Style {
                    background: Some(Background::Color(theme.palette.border)),
                    ..container::Style::default()
                }),
        )
        .padding([SEPARATOR_HEIGHT / 2, 0])
        .width(Length::Fill)
        .into();
    }

    let color = if !entry.enabled {
        theme.palette.muted
    } else if entry.danger {
        theme.palette.danger
    } else {
        theme.palette.fg
    };
    let hover = Color {
        a: 0.08,
        ..theme.palette.fg
    };

    button(
        text(entry.label.clone())
            .size(theme.text_size(theme.text.size))
            .font(theme.font(FontKind::Text))
            .color(color),
    )
    .width(Length::Fill)
    .height(Length::Fixed(f32::from(ROW_HEIGHT)))
    .padding([0, 8 + u16::from(entry.indent) * 12])
    .on_press_maybe(entry.enabled.then(|| entry.on_press.clone()).flatten())
    .style(move |_theme, status| button::Style {
        background: matches!(status, Status::Hovered | Status::Pressed)
            .then_some(Background::Color(hover)),
        text_color: color,
        border: Border::default().rounded(6),
        ..button::Style::default()
    })
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(label: &str) -> MenuEntry {
        MenuEntry::row(label.to_owned(), None)
    }

    #[test]
    fn height_counts_rows_separators_header_and_padding() {
        let entries = vec![
            row("Lock"),
            row("Log out"),
            MenuEntry::separator(),
            row("Reboot"),
        ];
        assert_eq!(menu_height(&entries, false), 24 + 36 * 3 + 9);
        assert_eq!(menu_height(&entries, true), 24 + 48 + 36 * 3 + 9);
    }

    #[test]
    fn empty_menu_is_padding_only() {
        assert_eq!(menu_height(&[], false), 24);
        assert_eq!(menu_height(&[], true), 72);
    }

    #[test]
    fn surface_height_adds_the_slider_row() {
        let entries = vec![row("Mute")];
        let state = MenuState {
            entries,
            slider: None,
            ..MenuState::default()
        };
        assert_eq!(surface_height(&state), 24 + 36);
        let state = MenuState {
            slider: Some(40),
            ..state
        };
        assert_eq!(surface_height(&state), 24 + 36 + 36);
    }

    #[test]
    fn row_without_a_message_is_disabled() {
        let entry = MenuEntry::row("Later", None);
        assert!(!entry.enabled);
        assert!(!entry.separator);
        assert!(!entry.danger);
    }
}
