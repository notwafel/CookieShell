//! The terminal mock-up card: title bar, logo and facts.

use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Background, Border, Color, Element, Length};

use cookieshell::config::Fastfetch;
use cookieshell::theme::Theme;

use crate::app::Settings;
use crate::design;
use crate::fastfetch;
use crate::message::Message;

const DARK: Color = Color::from_rgb(0.07, 0.07, 0.08);
const LIGHT: Color = Color::from_rgb(0.88, 0.88, 0.9);
const DIM: Color = Color::from_rgb(0.55, 0.55, 0.58);
const MONOSPACE: iced::Font = iced::Font::MONOSPACE;

pub(super) fn terminal<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let terminal = &state.config.terminal;
    let shell = terminal.shell();
    let body = if terminal.fastfetch.enabled {
        output(state, shell.name())
    } else {
        idle(state)
    };
    let content = column![title_bar(shell.name(), theme), divider(theme), body].spacing(12);
    let border = theme.palette.border;
    let radius = theme.card_radius(14.0);
    container(content)
        .padding(16)
        .width(Length::Fill)
        .style(move |_iced| container::Style {
            background: Some(Background::Color(DARK)),
            border: Border {
                color: border,
                width: 1.0,
                radius: radius.into(),
            },
            ..container::Style::default()
        })
        .into()
}

/// Fastfetch output built from real host facts.
fn output<'a>(state: &'a Settings, shell: &str) -> Element<'a, Message> {
    let theme = &state.theme;
    let cfg = &state.config.terminal.fastfetch;
    let title = format!("{}@{}", state.user, hostname(state));
    let title_color = if cfg.theme_colors {
        theme.palette.accent
    } else {
        LIGHT
    };
    let mut facts = column![text(title).size(13.0).font(MONOSPACE).color(title_color)].spacing(4);
    for (key, value) in fastfetch::facts(cfg, &state.host, shell) {
        facts = facts.push(fact_row(key, value, cfg, theme));
    }
    let facts: Element<'a, Message> = facts.into();
    let color = if cfg.theme_colors {
        theme.palette.accent
    } else {
        LIGHT
    };
    match fastfetch::normalize_logo(&cfg.logo) {
        "none" => facts,
        "distro" => row![logo(fastfetch::distro_ascii().to_owned(), LIGHT), facts]
            .spacing(24)
            .into(),
        _ => row![logo(fastfetch::logo_plain(), color), facts]
            .spacing(24)
            .into(),
    }
}

/// A plain prompt when Fastfetch is off.
fn idle<'a>(state: &'a Settings) -> Element<'a, Message> {
    let title = format!("{}@{}", state.user, hostname(state));
    column![
        text(title).size(12.0).font(MONOSPACE).color(LIGHT),
        text("❯").size(12.0).font(MONOSPACE).color(LIGHT),
    ]
    .spacing(6)
    .into()
}

fn fact_row<'a>(
    key: &'static str,
    value: String,
    cfg: &Fastfetch,
    theme: &Theme,
) -> Element<'a, Message> {
    let label = if fastfetch::normalize_labels(&cfg.labels) == "words" {
        word(key)
    } else {
        fastfetch::label_icon(key)
    };
    let key_color = if cfg.theme_colors {
        theme.palette.accent
    } else {
        DIM
    };
    row![
        text(label)
            .size(12.0)
            .font(MONOSPACE)
            .color(key_color)
            .width(Length::Fixed(70.0)),
        text(value).size(12.0).font(MONOSPACE).color(LIGHT),
    ]
    .spacing(8)
    .into()
}

/// Word label for `key`, used when labels are `words`.
fn word(key: &str) -> &'static str {
    match key {
        "os" => "OS",
        "host" => "Host",
        "kernel" => "Kernel",
        "uptime" => "Uptime",
        "shell" => "Shell",
        "wm" => "WM",
        "cpu" => "CPU",
        "memory" => "Memory",
        _ => "",
    }
}

fn logo<'a>(art: String, color: Color) -> Element<'a, Message> {
    container(text(art).size(10.0).font(MONOSPACE).color(color))
        .width(Length::Fixed(150.0))
        .into()
}

fn title_bar<'a>(shell: &str, theme: &Theme) -> Element<'a, Message> {
    let dots = row![
        dot(Color::from_rgb(0.9, 0.35, 0.35)),
        dot(Color::from_rgb(0.95, 0.75, 0.3)),
        dot(Color::from_rgb(0.4, 0.8, 0.45)),
    ]
    .spacing(6);
    row![
        dots,
        text(format!("{shell} · cookieshell"))
            .size(12.0)
            .font(MONOSPACE)
            .color(theme.palette.muted),
    ]
    .spacing(12)
    .align_y(Alignment::Center)
    .into()
}

fn dot<'a>(color: Color) -> Element<'a, Message> {
    container(space())
        .width(8)
        .height(8)
        .style(move |_iced| container::Style {
            background: Some(Background::Color(color)),
            border: Border {
                radius: 4.0.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

fn divider<'a>(theme: &Theme) -> Element<'a, Message> {
    let color = design::alpha(theme.palette.muted, 0.2);
    container(space())
        .width(Length::Fill)
        .height(1)
        .style(move |_iced| container::Style {
            background: Some(Background::Color(color)),
            ..container::Style::default()
        })
        .into()
}

fn hostname(state: &Settings) -> String {
    if state.host.hostname.is_empty() {
        "cookieshell".to_owned()
    } else {
        state.host.hostname.clone()
    }
}
