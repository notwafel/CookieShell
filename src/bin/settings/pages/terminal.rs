//! Desktop > Terminal: terminal mock-up, Fastfetch preset and shell picker.

use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Alignment, Element, Length};

use cookieshell::config::Shell;
use cookieshell::theme::Theme;

use crate::app::Settings;
use crate::design;
use crate::message::Message;
use crate::widgets;

mod preview;

pub fn view<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let heading = column![
        text("Your terminal").size(30.0).color(theme.palette.fg),
        text("What opens when you start a shell.")
            .size(13.0)
            .color(theme.palette.muted),
    ]
    .spacing(6);
    let content = column![
        heading,
        preview::terminal(state),
        fastfetch_section(state),
        shell_section(state),
    ]
    .spacing(18);
    let mut body = column![scrollable(content).height(Length::Fill)].spacing(12);
    if let Some(error) = &state.terminal_error {
        body = body.push(text(error).size(12.0).color(theme.palette.danger));
    }
    body = body.push(reset(theme));
    container(body)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn fastfetch_section<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let fastfetch = &state.config.terminal.fastfetch;
    let icons = state.config.appearance.components.icons_in_switches;
    let body = column![
        toggle_row(
            "Show it when a terminal opens",
            fastfetch.enabled,
            Message::TerminalToggle(!fastfetch.enabled),
            icons,
            theme,
        ),
        option_row(
            "Logo",
            &[("Distro", "distro"), ("Cookie", "cookie"), ("None", "none")],
            &fastfetch.logo,
            Message::FastfetchLogo,
            theme,
        ),
        option_row(
            "Info",
            &[
                ("Everything", "everything"),
                ("The main", "main"),
                ("A little", "little"),
            ],
            &fastfetch.info,
            Message::FastfetchInfo,
            theme,
        ),
        option_row(
            "Labels",
            &[("Words", "words"), ("Icons", "icons")],
            &fastfetch.labels,
            Message::FastfetchLabels,
            theme,
        ),
        toggle_row(
            "Theme colors",
            fastfetch.theme_colors,
            Message::FastfetchColors(!fastfetch.theme_colors),
            icons,
            theme,
        ),
    ]
    .spacing(14);
    section(
        "Fastfetch",
        "The logo and facts about your computer that a terminal shows.",
        body.into(),
        theme,
    )
}

fn shell_section<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let current = state.config.terminal.shell();
    let cards = row![
        shell_card(Shell::Fish, current == Shell::Fish, theme),
        shell_card(Shell::Zsh, current == Shell::Zsh, theme),
        shell_card(Shell::Bash, current == Shell::Bash, theme),
    ]
    .spacing(12);
    section(
        "Shell",
        "What you type commands into. New terminals start it, with the same prompt and colors.",
        cards.into(),
        theme,
    )
}

fn shell_card<'a>(shell: Shell, in_use: bool, theme: &Theme) -> Element<'a, Message> {
    let accent = theme.palette.accent;
    let mut heading = row![
        text(shell.name())
            .size(theme.text_size(16.0))
            .color(theme.palette.fg)
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    if in_use {
        heading = heading.push(
            container(text("In use").size(theme.text_size(10.0)).color(accent))
                .padding([2, 8])
                .style(move |_iced| container::Style {
                    background: Some(iced::Background::Color(design::alpha(accent, 0.16))),
                    border: iced::Border {
                        radius: 999.0.into(),
                        ..iced::Border::default()
                    },
                    ..container::Style::default()
                }),
        );
    }
    let body = column![
        heading,
        text(description(shell))
            .size(theme.text_size(12.0))
            .color(theme.palette.muted),
    ]
    .spacing(6);
    design::card_button(body, theme, Message::ShellSelected(shell.name().to_owned()))
}

fn description(shell: Shell) -> &'static str {
    match shell {
        Shell::Fish => "Smart suggestions and sane defaults out of the box.",
        Shell::Zsh => "Bash-compatible, with powerful plugins.",
        Shell::Bash => "Everywhere, with nothing to set up.",
    }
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

fn option_row<'a>(
    label: &'a str,
    options: &[(&'a str, &'a str)],
    selected: &'a str,
    message: fn(String) -> Message,
    theme: &Theme,
) -> Element<'a, Message> {
    let mut chips = row![].spacing(8);
    for (text_label, value) in options {
        chips = chips.push(
            button(widgets::chip(
                text_label,
                selected.eq_ignore_ascii_case(value),
                theme,
            ))
            .padding(0)
            .style(widgets::bare_button())
            .on_press(message((*value).to_owned())),
        );
    }
    row![
        text(label)
            .size(theme.text_size(14.0))
            .color(theme.palette.fg)
            .width(Length::Fill),
        chips,
    ]
    .spacing(16)
    .align_y(Alignment::Center)
    .into()
}

fn reset<'a>(theme: &'a Theme) -> Element<'a, Message> {
    button(
        text("Reset terminal")
            .size(theme.text_size(13.0))
            .color(theme.palette.fg),
    )
    .padding([8, 14])
    .style(design::rail_button(theme, false))
    .on_press(Message::ResetTerminal)
    .into()
}
