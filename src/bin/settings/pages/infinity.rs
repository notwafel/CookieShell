//! Desktop > Infinity Desktop: canvas mode, snap-back and the desktop list.

use std::ops::RangeInclusive;

use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Alignment, Background, Border, Element, Length};

use cookieshell::theme::Theme;

use crate::app::Settings;
use crate::design;
use crate::message::Message;
use crate::widgets;

mod list;

pub fn view<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let content = column![
        header(theme),
        modes(state),
        snapping(state),
        radius(state),
        list::card(state),
        reset(theme),
    ]
    .spacing(18);
    container(scrollable(content).height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn header<'a>(theme: &'a Theme) -> Element<'a, Message> {
    column![
        design::page_title("Infinity Desktop", theme),
        text(
            "Each desktop is a region of driftwm's infinite canvas. \
             Turn the canvas off to behave like a normal tiling desktop."
        )
        .size(theme.text_size(13.0))
        .color(theme.palette.muted),
    ]
    .spacing(6)
    .into()
}

fn modes<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let mode = &state.config.desktops.mode;
    let cards = row![
        mode_card(
            "Infinite canvas",
            mode.eq_ignore_ascii_case("canvas"),
            "canvas",
            theme
        ),
        mode_card(
            "Fixed desktops",
            mode.eq_ignore_ascii_case("fixed"),
            "fixed",
            theme
        ),
    ]
    .spacing(12);
    section(
        "Mode",
        "How the camera treats each desktop.",
        cards.into(),
        theme,
    )
}

fn mode_card<'a>(
    title: &'a str,
    active: bool,
    value: &'a str,
    theme: &Theme,
) -> Element<'a, Message> {
    let accent = theme.palette.accent;
    let mut heading = row![
        text(title)
            .size(theme.text_size(15.0))
            .color(theme.palette.fg)
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    if active {
        heading = heading.push(
            container(text("In use").size(theme.text_size(10.0)).color(accent))
                .padding([2, 8])
                .style(move |_iced| container::Style {
                    background: Some(Background::Color(design::alpha(accent, 0.16))),
                    border: Border {
                        radius: 999.0.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }),
        );
    }
    design::card_button(heading, theme, Message::InfinityMode(value.to_owned()))
}

fn snapping<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let desktops = &state.config.desktops;
    let icons = state.config.appearance.components.icons_in_switches;
    let thickness = state.config.appearance.components.slider_thickness;
    let mut body = column![toggle_row(
        "Snap back",
        desktops.snap_back,
        Message::InfinitySnap(!desktops.snap_back),
        icons,
        theme,
    )]
    .spacing(14);
    body = body.push(if desktops.snap_back {
        slider_row(
            "Idle before snapping",
            format!("{} ms", desktops.idle_ms),
            200.0..=3000.0,
            desktops.idle_ms as f32,
            50.0,
            Message::InfinityIdle,
            theme,
            thickness,
        )
    } else {
        disabled_row("Idle before snapping", "Off", theme)
    });
    section(
        "Snap back",
        "Bring the camera back to the active desktop after a pause.",
        body.into(),
        theme,
    )
}

fn radius<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let radius = state.config.desktops.active_radius;
    let thickness = state.config.appearance.components.slider_thickness;
    let body = slider_row(
        "",
        format!("{radius:.0}"),
        200.0..=2000.0,
        radius as f32,
        50.0,
        Message::InfinityRadius,
        theme,
        thickness,
    );
    section(
        "Active radius",
        "How close the camera must be for a desktop to count as active.",
        body,
        theme,
    )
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

fn disabled_row<'a>(label: &'a str, value: &'a str, theme: &Theme) -> Element<'a, Message> {
    row![
        text(label)
            .size(theme.text_size(14.0))
            .color(theme.palette.muted)
            .width(Length::Fill),
        text(value)
            .size(theme.text_size(14.0))
            .color(theme.palette.muted),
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

pub(super) fn section<'a>(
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

fn reset<'a>(theme: &'a Theme) -> Element<'a, Message> {
    button(
        text("Reset desktops")
            .size(theme.text_size(13.0))
            .color(theme.palette.fg),
    )
    .padding([8, 14])
    .style(design::rail_button(theme, false))
    .on_press(Message::ResetDesktops)
    .into()
}
