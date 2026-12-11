//! About tab: distro badge, host facts and the update shortcut.
//!
//! The card is transparent: the panel's own background shows through, as the
//! design doc asks. Unknown values render `—` in the muted color.

use iced::widget::{column, container, row, scrollable, text};
use iced::{Alignment, Element, Length};

use crate::app::{App, Message};
use crate::services::hostinfo::{HostInfo, format_uptime};
use crate::theme::Theme;
use crate::widgets::icon::{self, icon};
use crate::widgets::pill;

const DASH: &str = "—";

/// About tab body.
pub fn view(app: &App) -> Element<'_, Message> {
    let theme = &app.theme;
    let host = &app.host;

    let header = row![
        distro_badge(host, theme),
        column![
            text(host.distro.clone())
                .size(theme.text.size + 6.0)
                .color(theme.palette.fg),
            text(value_or_dash(&host.hostname))
                .size(theme.text.size - 1.0)
                .color(theme.palette.muted),
        ]
        .spacing(2),
    ]
    .spacing(12)
    .align_y(Alignment::Center);

    let facts = column![
        fact("Distro", distro_label(host), true, theme),
        fact(
            "Kernel",
            value_or_dash(&host.kernel),
            !host.kernel.is_empty(),
            theme
        ),
        fact(
            "Hostname",
            value_or_dash(&host.hostname),
            !host.hostname.is_empty(),
            theme
        ),
        fact(
            "Session",
            value_or_dash(&host.session),
            !host.session.is_empty(),
            theme
        ),
        fact(
            "driftwm",
            host.driftwm.clone().unwrap_or_else(|| DASH.to_owned()),
            host.driftwm.is_some(),
            theme
        ),
        fact("Shell", host.shell_version.clone(), true, theme),
        fact("Uptime", format_uptime(host.uptime_secs), true, theme),
    ]
    .spacing(4);

    let updates = row![
        fact(
            "Updates",
            updates_label(host.updates),
            host.updates.is_some(),
            theme
        ),
        container(text("")).width(Length::Fill),
        pill(
            text("Update").size(theme.text.size),
            false,
            Some(Message::AboutUpdate),
            theme,
        ),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    container(scrollable(column![header, facts, updates].spacing(10)))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Embedded icon for a known distro; `None` renders the generic glyph.
fn distro_icon(distro: &str) -> Option<&'static [u8]> {
    distro
        .to_ascii_lowercase()
        .contains("arch")
        .then_some(icon::ARCH)
}

fn distro_badge<'a>(host: &HostInfo, theme: &Theme) -> Element<'a, Message> {
    match distro_icon(&host.distro) {
        Some(bytes) => icon(bytes, 40.0, theme.palette.accent),
        None => text("🐧").size(36.0).color(theme.palette.accent).into(),
    }
}

/// `distro version`, or just the distro when it has no version.
fn distro_label(host: &HostInfo) -> String {
    if host.version.is_empty() {
        host.distro.clone()
    } else {
        format!("{} {}", host.distro, host.version)
    }
}

fn value_or_dash(value: &str) -> String {
    if value.is_empty() {
        DASH.to_owned()
    } else {
        value.to_owned()
    }
}

fn updates_label(updates: Option<u32>) -> String {
    match updates {
        Some(0) => "up to date".to_owned(),
        Some(count) => format!("{count} available"),
        None => DASH.to_owned(),
    }
}

/// One two-column key/value row; `known` picks the foreground color.
fn fact<'a>(label: &'a str, value: String, known: bool, theme: &Theme) -> Element<'a, Message> {
    let value_color = if known {
        theme.palette.fg
    } else {
        theme.palette.muted
    };
    row![
        container(
            text(label)
                .size(theme.text.size - 1.0)
                .color(theme.palette.muted)
        )
        .width(Length::Fixed(88.0)),
        text(value).size(theme.text.size).color(value_color),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distro_icon_matches_arch_only() {
        assert_eq!(distro_icon("Arch Linux"), Some(icon::ARCH));
        assert_eq!(distro_icon("arch"), Some(icon::ARCH));
        assert!(distro_icon("Fedora Linux").is_none());
        assert!(distro_icon("Linux").is_none());
    }

    #[test]
    fn updates_label_covers_every_state() {
        assert_eq!(updates_label(None), DASH);
        assert_eq!(updates_label(Some(0)), "up to date");
        assert_eq!(updates_label(Some(3)), "3 available");
    }

    #[test]
    fn unknown_values_render_a_dash() {
        assert_eq!(value_or_dash(""), DASH);
        assert_eq!(value_or_dash("6.1.1"), "6.1.1");
        let host = HostInfo {
            distro: "Arch Linux".to_owned(),
            version: String::new(),
            kernel: String::new(),
            hostname: String::new(),
            uptime_secs: 0,
            session: String::new(),
            driftwm: None,
            shell_version: "0.1.0".to_owned(),
            updates: None,
        };
        assert_eq!(distro_label(&host), "Arch Linux");
    }
}
