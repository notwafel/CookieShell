//! Appearance > Components: switches, chips, sliders and links.

use iced::widget::{button, column, container, row, scrollable, space, text};
use iced::{Alignment, Background, Border, Element, Length};

use cookieshell::theme::Theme;

use crate::app::Settings;
use crate::design;
use crate::message::Message;
use crate::widgets;

/// Which switch a [`Message::ComponentsToggle`] flips.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComponentToggle {
    IconsInSwitches,
}

pub fn view<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let content = column![
        icons(state),
        chips(theme),
        corners(theme),
        sliders(state),
        preview::progress(state),
        preview::buttons(theme),
        reset(theme),
    ]
    .spacing(18);
    container(scrollable(content).height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn icons<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let on = state.config.appearance.components.icons_in_switches;
    let toggle = button(widgets::switch(on, on, theme))
        .padding(0)
        .style(widgets::bare_button(theme))
        .on_press(Message::ComponentsToggle(ComponentToggle::IconsInSwitches));
    let header = row![
        column![
            text("Icons in switches")
                .size(theme.text_size(14.0))
                .color(theme.palette.fg),
            text("A check when on, a cross when off")
                .size(theme.text_size(11.0))
                .color(theme.palette.muted),
        ]
        .spacing(2)
        .width(Length::Fill),
        toggle,
    ]
    .spacing(16)
    .align_y(Alignment::Center);
    let previews = row![
        widgets::switch(true, on, theme),
        widgets::switch(false, on, theme),
        checkbox("On", true, theme),
        checkbox("Off", false, theme),
        radio("Radio", true, theme),
    ]
    .spacing(18)
    .align_y(Alignment::Center);
    design::card(column![header, previews].spacing(16), theme)
}

fn checkbox<'a>(label: &'a str, checked: bool, theme: &Theme) -> Element<'a, Message> {
    let accent = theme.palette.accent;
    let border = theme.palette.border;
    let mark = if checked { "✓" } else { "" };
    let box_view = container(text(mark).size(11.0).color(theme.palette.bg))
        .width(18)
        .height(18)
        .center_x(18)
        .center_y(18)
        .style(move |_iced| container::Style {
            background: checked.then_some(Background::Color(accent)),
            border: Border {
                color: if checked { accent } else { border },
                width: 1.0,
                radius: 5.0.into(),
            },
            ..container::Style::default()
        });
    row![
        box_view,
        text(label)
            .size(theme.text_size(12.0))
            .color(theme.palette.fg)
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

fn radio<'a>(label: &'a str, selected: bool, theme: &Theme) -> Element<'a, Message> {
    let accent = theme.palette.accent;
    let border = theme.palette.border;
    let dot = container(space())
        .width(8)
        .height(8)
        .style(move |_iced| container::Style {
            background: selected.then_some(Background::Color(accent)),
            border: Border {
                radius: 4.0.into(),
                ..Border::default()
            },
            ..container::Style::default()
        });
    let ring = container(dot)
        .width(18)
        .height(18)
        .center_x(18)
        .center_y(18)
        .style(move |_iced| container::Style {
            border: Border {
                color: if selected { accent } else { border },
                width: 1.5,
                radius: 9.0.into(),
            },
            ..container::Style::default()
        });
    row![
        ring,
        text(label)
            .size(theme.text_size(12.0))
            .color(theme.palette.fg)
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

fn chips<'a>(theme: &'a Theme) -> Element<'a, Message> {
    let body = row![
        widgets::chip("Music", true, theme),
        widgets::chip("Videos", false, theme),
        widgets::chip("Games", false, theme),
    ]
    .spacing(8);
    preview::section(
        "Filter chips",
        "One choice, a check on the selected chip",
        body.into(),
        theme,
    )
}

fn corners<'a>(theme: &'a Theme) -> Element<'a, Message> {
    let body = row![
        text("Corner radius, slider thickness and shape share one style.")
            .size(theme.text_size(12.0))
            .color(theme.palette.muted)
            .width(Length::Fill),
        button(
            text("Shapes")
                .size(theme.text_size(13.0))
                .color(theme.palette.fg)
        )
        .padding([8, 14])
        .style(design::rail_button(theme, false))
        .on_press(Message::OpenShapes),
    ]
    .spacing(16)
    .align_y(Alignment::Center);
    preview::section(
        "Corners and shapes",
        "Pick the shape used by avatars, weather and artwork",
        body.into(),
        theme,
    )
}

fn sliders<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let thickness = state.config.appearance.components.slider_thickness;
    let header = row![
        column![
            text("Slider thickness")
                .size(theme.text_size(14.0))
                .color(theme.palette.fg),
            text("Volume and every slider in the shell")
                .size(theme.text_size(11.0))
                .color(theme.palette.muted),
        ]
        .spacing(2)
        .width(Length::Fill),
        text(format!("{thickness:.1}×"))
            .size(theme.text_size(14.0))
            .color(theme.palette.fg),
        container(widgets::slider(
            0.5..=2.0,
            thickness,
            0.05,
            thickness,
            Message::SliderThickness,
            Message::CommitSliderThickness,
            theme,
        ))
        .width(220),
    ]
    .spacing(16)
    .align_y(Alignment::Center);
    let volume = row![
        text("Volume")
            .size(theme.text_size(12.0))
            .color(theme.palette.muted)
            .width(60),
        container(widgets::slider(
            0.0..=100.0,
            60.0,
            1.0,
            thickness,
            |_| Message::Noop,
            Message::Noop,
            theme,
        ))
        .width(Length::Fill),
    ]
    .spacing(12)
    .align_y(Alignment::Center);
    preview::section(
        "Sliders",
        "0.5 is hairline, 2.0 is chunky",
        column![header, volume].spacing(16).into(),
        theme,
    )
}

fn reset<'a>(theme: &'a Theme) -> Element<'a, Message> {
    button(
        text("Reset components")
            .size(theme.text_size(13.0))
            .color(theme.palette.fg),
    )
    .padding([8, 14])
    .style(design::rail_button(theme, false))
    .on_press(Message::ResetComponents)
    .into()
}

mod preview;
