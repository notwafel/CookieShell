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

    let title = text(distro_label(host))
        .size(theme.text.size + 6.0)
        .color(theme.palette.fg);
    let header: Element<'_, Message> = match distro_badge(host, theme) {
        Some(badge) => row![badge, title]
            .spacing(12)
            .align_y(Alignment::Center)
            .into(),
        None => title.into(),
    };

    let facts = column![
        fact("Kernel", value_or_dash(&host.kernel), theme),
        fact("Hostname", value_or_dash(&host.hostname), theme),
        fact("Session", value_or_dash(&host.session), theme),
        fact(
            "driftwm",
            host.driftwm.clone().unwrap_or_else(|| DASH.to_owned()),
            theme
        ),
        fact("Shell", host.shell_version.clone(), theme),
        fact("Uptime", uptime_label(host.uptime_secs), theme),
    ]
    .spacing(4);

    let updates = row![
        fact("Updates", updates_label(host.updates), theme),
        container(text("")).width(Length::Fill),
        pill(
            text("Update").size(theme.text.size),
            false,
            Some(Message::AboutUpdate),
            theme,
            theme.window_style.corner_radius,
        ),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    container(scrollable(column![header, facts, updates].spacing(10)))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Embedded icon for a known distro; `None` when there is no asset.
fn distro_icon(distro: &str) -> Option<&'static [u8]> {
    distro
        .to_ascii_lowercase()
        .contains("arch")
        .then_some(icon::ARCH)
}

/// Arch icon when the distro name says Arch; unknown distros get no icon.
///
/// shortcut: a real distro icon map is polish; add assets when they land.
fn distro_badge<'a>(host: &HostInfo, theme: &Theme) -> Option<Element<'a, Message>> {
    distro_icon(&host.distro).map(|bytes| icon(bytes, 40.0, theme.palette.accent))
}

/// Distro name with the version appended only when the name lacks it.
fn distro_label(host: &HostInfo) -> String {
    if host.version.is_empty() || host.distro.contains(&host.version) {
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

fn uptime_label(uptime_secs: Option<u64>) -> String {
    uptime_secs
        .map(format_uptime)
        .unwrap_or_else(|| DASH.to_owned())
}

fn updates_label(updates: Option<u32>) -> String {
    match updates {
        Some(0) => "up to date".to_owned(),
        Some(count) => format!("{count} available"),
        None => DASH.to_owned(),
    }
}

/// One two-column key/value row; `—` values use the muted color.
fn fact<'a>(label: &'a str, value: String, theme: &Theme) -> Element<'a, Message> {
    let value_color = if value == DASH {
        theme.palette.muted
    } else {
        theme.palette.fg
    };
    row![
        container(
            text(label)
                .size(theme.text.size - 1.0)
                .color(theme.palette.muted)
        )
        .width(Length::Fixed(theme.text.size * 7.0)),
        text(value).size(theme.text.size).color(value_color),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host() -> HostInfo {
        HostInfo {
            distro: "Arch Linux".to_owned(),
            version: "rolling".to_owned(),
            kernel: String::new(),
            hostname: String::new(),
            uptime_secs: None,
            session: String::new(),
            driftwm: None,
            shell_version: "0.1.0".to_owned(),
            updates: None,
            cpu: String::new(),
            memory: String::new(),
        }
    }

    #[test]
    fn distro_icon_matches_arch_only() {
        assert_eq!(distro_icon("Arch Linux"), Some(icon::ARCH));
        assert_eq!(distro_icon("arch"), Some(icon::ARCH));
        assert!(distro_icon("Fedora Linux").is_none());
        assert!(distro_icon("Linux").is_none());
    }

    #[test]
    fn distro_label_does_not_repeat_the_version() {
        let mut host = host();
        assert_eq!(distro_label(&host), "Arch Linux rolling");
        host.distro = "Debian GNU/Linux 12 (bookworm)".to_owned();
        host.version = "12".to_owned();
        assert_eq!(distro_label(&host), "Debian GNU/Linux 12 (bookworm)");
        host.version = String::new();
        assert_eq!(distro_label(&host), host.distro);
    }

    #[test]
    fn updates_label_covers_every_state() {
        assert_eq!(updates_label(None), DASH);
        assert_eq!(updates_label(Some(0)), "up to date");
        assert_eq!(updates_label(Some(3)), "3 available");
    }

    #[test]
    fn uptime_label_hides_an_unreadable_uptime() {
        assert_eq!(uptime_label(None), DASH);
        assert_eq!(uptime_label(Some(0)), "0m");
        assert_eq!(uptime_label(Some(3660)), "1h 1m");
    }

    #[test]
    fn unknown_values_render_a_dash() {
        assert_eq!(value_or_dash(""), DASH);
        assert_eq!(value_or_dash("6.1.1"), "6.1.1");
    }
}
