//! Home page: greeting, palette, shell status, shortcuts and a tip.

use chrono::Timelike;
use iced::widget::{column, container, row, text};
use iced::{Color, Element, Length};

use cookieshell::ipc::server;
use cookieshell::theme::{Theme, palette, parse_color};

use crate::app::Settings;
use crate::design;
use crate::message::Message;
use crate::pages::Page;

/// Greeting for the local hour.
pub fn greeting(hour: u32) -> &'static str {
    if (5..18).contains(&hour) {
        "Dzień dobry"
    } else {
        "Dobry wieczór"
    }
}

/// The default page.
pub fn view<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let greeting = format!("{}, {}", greeting(chrono::Local::now().hour()), state.user);
    let header = column![
        text(greeting).size(30.0).color(theme.palette.fg),
        text("Ustawienia CookieShell")
            .size(13.0)
            .color(theme.palette.muted),
    ]
    .spacing(6);

    let left = column![palette_card(state), shortcuts_card(theme)]
        .spacing(16)
        .width(Length::Fill);
    let right = column![shell_card(state), tip_card(theme)]
        .spacing(16)
        .width(Length::Fill);
    let cards = row![left, right].spacing(16).width(Length::Fill);

    container(column![header, cards].spacing(26))
        .width(Length::Fill)
        .max_width(design::CONTENT_MAX_WIDTH)
        .height(Length::Fill)
        .padding([0, 8])
        .into()
}

fn palette_card<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let name = state.config.appearance.colors.palette.trim();
    let named = palette::get(if name.is_empty() {
        palette::DEFAULT_NAME
    } else {
        name
    })
    .unwrap_or(palette::GRAY);
    let dynamic = name.eq_ignore_ascii_case("dynamic");
    let swatches = row![
        design::swatch(
            swatch_color(dynamic, named.background, theme.palette.bg),
            theme
        ),
        design::swatch(
            swatch_color(dynamic, named.muted, theme.palette.muted),
            theme
        ),
        design::swatch(
            swatch_color(dynamic, named.accent, theme.palette.accent),
            theme
        ),
        design::swatch(
            swatch_color(dynamic, named.foreground, theme.palette.fg),
            theme
        ),
    ]
    .spacing(6);
    let body = column![
        label("Motyw", theme),
        text(palette_label(name)).size(22.0).color(theme.palette.fg),
        swatches,
    ]
    .spacing(10);
    design::card_button(body, theme, Message::Navigate(Page::Appearance))
}

fn shell_card<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let running = server::socket_path().is_some_and(|path| path.exists());
    let desktops = state.config.desktops.items.len().to_string();
    let body = column![
        label("Powłoka", theme),
        text(if running { "działa" } else { "nie działa" })
            .size(22.0)
            .color(if running {
                theme.palette.accent
            } else {
                theme.palette.muted
            }),
        info_row("Wersja", state.host.shell_version.clone(), theme),
        info_row("Desktopy", desktops, theme),
    ]
    .spacing(10);
    design::card(body, theme)
}

fn shortcuts_card<'a>(theme: &'a Theme) -> Element<'a, Message> {
    let body = column![
        label("Skróty", theme),
        shortcut("SUPER+S", "Ustawienia", theme),
        shortcut("SUPER+1..4", "Desktopy", theme),
        shortcut("SUPER+Tab", "Następny desktop", theme),
    ]
    .spacing(8);
    design::card(body, theme)
}

fn tip_card<'a>(theme: &'a Theme) -> Element<'a, Message> {
    let body = column![
        label("Wskazówka", theme),
        text("Ustawienia zapisują ten sam config, który czyta shell; zmiany działają od razu.")
            .size(13.0)
            .color(theme.palette.fg),
    ]
    .spacing(10);
    design::card(body, theme)
}

fn label<'a>(value: &'a str, theme: &Theme) -> Element<'a, Message> {
    text(value).size(12.0).color(theme.palette.muted).into()
}

fn info_row<'a>(name: &'a str, value: String, theme: &Theme) -> Element<'a, Message> {
    row![
        text(name)
            .size(12.0)
            .color(theme.palette.muted)
            .width(Length::Fill),
        text(value).size(12.0).color(theme.palette.fg),
    ]
    .into()
}

fn shortcut<'a>(keys: &'a str, action: &'a str, theme: &Theme) -> Element<'a, Message> {
    row![
        design::key_pill(keys, theme),
        text(action).size(13.0).color(theme.palette.fg),
    ]
    .spacing(10)
    .align_y(iced::Alignment::Center)
    .into()
}

/// Swatch color: the live theme color for `dynamic`, else the named palette's.
fn swatch_color(dynamic: bool, value: &str, live: Color) -> Color {
    if dynamic {
        live
    } else {
        parse_color(value).unwrap_or(live)
    }
}

/// Palette name as shown on the card; the empty name means gray.
pub(crate) fn palette_label(name: &str) -> String {
    let name = if name.is_empty() { "gray" } else { name };
    name.split(' ')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_follows_the_hour() {
        assert_eq!(greeting(8), "Dzień dobry");
        assert_eq!(greeting(17), "Dzień dobry");
        assert_eq!(greeting(18), "Dobry wieczór");
        assert_eq!(greeting(2), "Dobry wieczór");
    }

    #[test]
    fn palette_labels_are_capitalized() {
        assert_eq!(palette_label("navy"), "Navy");
        assert_eq!(palette_label("rose pine"), "Rose Pine");
        assert_eq!(palette_label(""), "Gray");
    }
}
