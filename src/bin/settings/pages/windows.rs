//! Appearance > Windows: borders, corners, window shadows and shell shadows.

use std::ops::RangeInclusive;

use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Alignment, Element, Length};

use cookieshell::theme::Theme;

use crate::app::Settings;
use crate::design;
use crate::message::Message;
use crate::widgets;

mod preview;

pub fn view<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let content = column![
        preview::previews(state),
        borders(state),
        shadows(state),
        shell_shadows(state),
        reset(theme),
    ]
    .spacing(18);
    container(scrollable(content).height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Border thickness and corner rounding for CookieShell windows.
fn borders<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let windows = &state.config.appearance.windows;
    let thickness = state.config.appearance.components.slider_thickness;
    let body = column![
        slider_row(
            "Border thickness",
            format!("{} px", windows.border),
            0.0..=8.0,
            windows.border as f32,
            1.0,
            Message::WindowBorder,
            theme,
            thickness,
        ),
        slider_row(
            "Corner rounding",
            format!("{} px", windows.corner_radius),
            0.0..=32.0,
            windows.corner_radius as f32,
            1.0,
            Message::WindowCornerRadius,
            theme,
            thickness,
        ),
    ]
    .spacing(14);
    section(
        "Borders and corners",
        "Applied to CookieShell windows; other apps are drawn by driftwm.",
        body.into(),
        theme,
    )
}

fn shadows<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let windows = &state.config.appearance.windows;
    let thickness = state.config.appearance.components.slider_thickness;
    let icons = state.config.appearance.components.icons_in_switches;
    let body = column![
        toggle_row(
            "Enable window shadows",
            windows.shadows,
            Message::WindowShadows(!windows.shadows),
            icons,
            theme,
        ),
        slider_row(
            "Thickness",
            format!("{} px", windows.shadow_thickness),
            0.0..=32.0,
            windows.shadow_thickness as f32,
            1.0,
            Message::WindowShadowThickness,
            theme,
            thickness,
        ),
        slider_row(
            "Intensity",
            format!("{} %", windows.shadow_intensity),
            0.0..=100.0,
            windows.shadow_intensity as f32,
            1.0,
            Message::WindowShadowIntensity,
            theme,
            thickness,
        ),
    ]
    .spacing(14);
    section(
        "Shadows",
        "A soft shadow behind each window",
        body.into(),
        theme,
    )
}

fn shell_shadows<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let windows = &state.config.appearance.windows;
    let thickness = state.config.appearance.components.slider_thickness;
    let icons = state.config.appearance.components.icons_in_switches;
    let body = column![
        toggle_row(
            "Enable shell shadows",
            windows.shell_shadows,
            Message::ShellShadows(!windows.shell_shadows),
            icons,
            theme,
        ),
        toggle_row(
            "Bar",
            windows.shell_bar,
            Message::ShellBar(!windows.shell_bar),
            icons,
            theme,
        ),
        toggle_row(
            "Panels and pop-ups",
            windows.shell_panels,
            Message::ShellPanels(!windows.shell_panels),
            icons,
            theme,
        ),
        toggle_row(
            "Desktop widgets",
            windows.shell_widgets,
            Message::ShellWidgets(!windows.shell_widgets),
            icons,
            theme,
        ),
        toggle_row(
            "Notifications",
            windows.shell_notifications,
            Message::ShellNotifications(!windows.shell_notifications),
            icons,
            theme,
        ),
        slider_row(
            "Thickness",
            format!("{} px", windows.shell_thickness),
            0.0..=32.0,
            windows.shell_thickness as f32,
            1.0,
            Message::ShellThickness,
            theme,
            thickness,
        ),
        slider_row(
            "Intensity",
            format!("{} %", windows.shell_intensity),
            0.0..=100.0,
            windows.shell_intensity as f32,
            1.0,
            Message::ShellIntensity,
            theme,
            thickness,
        ),
    ]
    .spacing(12);
    section(
        "Shell shadows",
        "Under the bar, panels, widgets and notifications: drawn by the shell itself",
        body.into(),
        theme,
    )
}

/// A card with a heading and its description.
fn section<'a>(
    title: &'a str,
    description: &'a str,
    body: Element<'a, Message>,
    theme: &Theme,
) -> Element<'a, Message> {
    let header = column![
        text(title)
            .size(theme.text_size(16.0))
            .color(theme.palette.fg),
        text(description)
            .size(theme.text_size(12.0))
            .color(theme.palette.muted),
    ]
    .spacing(2);
    design::card(column![header, body].spacing(14), theme)
}

fn toggle_row<'a>(
    label: &'a str,
    on: bool,
    message: Message,
    icons: bool,
    theme: &Theme,
) -> Element<'a, Message> {
    let toggle = button(widgets::switch(on, icons, theme))
        .padding(0)
        .style(widgets::bare_button())
        .on_press(message);
    row![
        text(label)
            .size(theme.text_size(14.0))
            .color(theme.palette.fg)
            .width(Length::Fill),
        toggle,
    ]
    .spacing(16)
    .align_y(Alignment::Center)
    .into()
}

#[allow(clippy::too_many_arguments)]
fn slider_row<'a>(
    label: &'a str,
    value: String,
    range: RangeInclusive<f32>,
    current: f32,
    step: f32,
    on_change: fn(f32) -> Message,
    theme: &Theme,
    thickness: f32,
) -> Element<'a, Message> {
    row![
        text(label)
            .size(theme.text_size(14.0))
            .color(theme.palette.fg)
            .width(Length::Fill),
        text(value)
            .size(theme.text_size(14.0))
            .color(theme.palette.fg),
        container(widgets::slider(
            range, current, step, thickness, on_change, theme
        ))
        .width(220),
    ]
    .spacing(16)
    .align_y(Alignment::Center)
    .into()
}

fn reset<'a>(theme: &'a Theme) -> Element<'a, Message> {
    button(
        text("Reset windows")
            .size(theme.text_size(13.0))
            .color(theme.palette.fg),
    )
    .padding([8, 14])
    .style(design::rail_button(theme, false))
    .on_press(Message::ResetWindows)
    .into()
}
