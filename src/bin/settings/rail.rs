//! Rail navigation: avatar, Home, separator, Wallpaper, Appearance, Desktop.

use iced::widget::{button, column, container, text, tooltip};
use iced::{Element, Length};

use cookieshell::theme::Theme;
use cookieshell::widgets::icon;

use crate::design;
use crate::message::Message;
use crate::pages::Page;
use crate::profile;

const HOME: &[u8] = include_bytes!("../../../assets/icons/home.svg");
const APPEARANCE: &[u8] = include_bytes!("../../../assets/icons/appearance.svg");
const DESKTOP: &[u8] = include_bytes!("../../../assets/icons/desktop.svg");
const IMAGE: &[u8] = include_bytes!("../../../assets/icons/image.svg");

/// The left rail: avatar on top, then the page buttons.
pub fn view<'a>(
    page: Page,
    user: &'a str,
    avatar: Option<&'a iced::widget::image::Handle>,
    theme: &'a Theme,
) -> Element<'a, Message> {
    let avatar_button = button(profile::avatar(avatar, user, 44.0, theme))
        .padding(0)
        .style(design::plain_button(theme))
        .on_press(Message::OpenProfile);

    column![
        container(avatar_button).center_x(Length::Fill),
        nav(page, Page::Home, HOME, "Home", theme),
        separator(theme),
        nav(page, Page::Wallpaper, IMAGE, "Wallpaper", theme),
        nav(page, Page::Appearance, APPEARANCE, "Appearance", theme),
        nav(page, Page::Desktop, DESKTOP, "Desktop", theme),
    ]
    .spacing(8)
    .padding([16, 0])
    .width(design::RAIL_WIDTH)
    .height(Length::Fill)
    .align_x(iced::Alignment::Center)
    .into()
}

fn nav<'a>(
    page: Page,
    target: Page,
    bytes: &'static [u8],
    label: &'static str,
    theme: &'a Theme,
) -> Element<'a, Message> {
    let active = page == target;
    let color = if active {
        theme.palette.accent
    } else {
        theme.palette.muted
    };
    let button = button(icon::icon(bytes, 22.0, color))
        .padding(12)
        .style(design::rail_button(theme, active));
    let button = if target.enabled() {
        button.on_press(Message::Navigate(target))
    } else {
        button
    };
    tooltip(
        button,
        container(text(if target.enabled() { label } else { "Wkrótce" }).size(12.0)).padding(6),
        tooltip::Position::Right,
    )
    .into()
}

fn separator<'a>(theme: &Theme) -> Element<'a, Message> {
    let color = theme.palette.border;
    container(iced::widget::space())
        .width(40)
        .height(1)
        .style(move |_theme| container::Style {
            background: Some(iced::Background::Color(color)),
            ..container::Style::default()
        })
        .into()
}
