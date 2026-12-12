//! System tab: CPU, RAM and disk rings, stat cards and shortcut buttons.

use iced::widget::{column, container, row, scrollable, text};
use iced::{Element, Length};

use crate::app::{App, Message};
use crate::services::ServiceState;
use crate::services::network::WifiState;
use crate::services::sysinfo::Snapshot;
use crate::theme::Theme;
use crate::util::{spawn, truncate_at_chars};
use crate::widgets::{card_width, pill, ring};

const DASH: &str = "—";
const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

/// One shortcut button in the System tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    MuteMic,
    Btop,
    Network,
}

impl Action {
    /// Program and arguments to spawn.
    pub fn command(self) -> &'static [&'static str] {
        match self {
            Self::MuteMic => &["pactl", "set-source-mute", "@DEFAULT_SOURCE@", "toggle"],
            Self::Btop => &["btop"],
            Self::Network => &["nm-connection-editor"],
        }
    }

    /// Spawn without waiting; a missing program is logged, never fatal.
    pub fn spawn(self) {
        let result = if self == Self::Btop {
            // btop needs a tty; the daemon's null stdio would make it exit.
            spawn::spawn_terminal("btop")
        } else {
            match self.command().split_first() {
                Some((program, args)) => spawn::spawn_detached(program, args),
                None => return,
            }
        };
        if let Err(error) = result {
            if self == Self::Btop {
                tracing::warn!(%error, "cannot open a terminal for btop");
            } else {
                tracing::warn!(%error, action = ?self, "system shortcut failed");
            }
        }
    }
}

/// System tab body.
pub fn view(app: &App) -> Element<'_, Message> {
    let theme = &app.theme;
    let snapshot = match &app.sys {
        ServiceState::Ready(snapshot) => Some(snapshot),
        ServiceState::Unavailable(_) => None,
    };
    let cpu = snapshot.map(|snapshot| snapshot.cpu);
    let mem = snapshot.and_then(|snapshot| memory_percent(snapshot.mem_used, snapshot.mem_total));
    let disk = snapshot.and_then(disk_percent);

    let rings = row![
        ring::ring(cpu, "CPU", percent_label(cpu), theme),
        ring::ring(mem, "RAM", memory_label(snapshot), theme),
        ring::ring(disk, "Disk", disk_label(snapshot), theme),
    ]
    .spacing(10);

    let wifi = match &app.network {
        ServiceState::Ready(network) if network.enabled && !network.ssid.is_empty() => {
            Some(network)
        }
        _ => None,
    };
    let battery = match &app.battery {
        ServiceState::Ready(state) => Some(state.percent),
        ServiceState::Unavailable(_) => None,
    };
    let cards = row![
        stat_card("Network", network_label(wifi), wifi.is_some(), theme),
        stat_card("Battery", battery_label(battery), battery.is_some(), theme),
        stat_card(
            "Temp",
            temp_label(snapshot.and_then(|snapshot| snapshot.temp_c)),
            snapshot.is_some_and(|snapshot| snapshot.temp_c.is_some()),
            theme,
        ),
    ]
    .spacing(8);

    let shortcuts = row![
        pill(
            text("Mute mic").size(theme.text.size),
            false,
            Some(Message::SystemShortcut(Action::MuteMic)),
            theme,
            theme.window_style.corner_radius,
        ),
        pill(
            text("btop").size(theme.text.size),
            false,
            Some(Message::SystemShortcut(Action::Btop)),
            theme,
            theme.window_style.corner_radius,
        ),
        pill(
            text("Network").size(theme.text.size),
            false,
            Some(Message::SystemShortcut(Action::Network)),
            theme,
            theme.window_style.corner_radius,
        ),
    ]
    .spacing(8);

    container(scrollable(column![rings, cards, shortcuts].spacing(12)))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Memory used share, 0–100; `None` without a total.
fn memory_percent(used_kib: u64, total_kib: u64) -> Option<f32> {
    (total_kib > 0).then_some(used_kib as f32 * 100.0 / total_kib as f32)
}

/// Disk used share, 0–100; `None` when `df` gave no total.
fn disk_percent(snapshot: &Snapshot) -> Option<f32> {
    (snapshot.disk_total > 0).then_some(snapshot.disk_used * 100.0)
}

fn percent_label(percent: Option<f32>) -> String {
    match percent {
        Some(percent) => format!("{:.0}%", percent.clamp(0.0, 100.0)),
        None => DASH.to_owned(),
    }
}

fn memory_label(snapshot: Option<&Snapshot>) -> String {
    match snapshot {
        Some(snapshot) if snapshot.mem_total > 0 => format!(
            "{:.1} / {:.1} GiB",
            snapshot.mem_used as f64 / (1024.0 * 1024.0),
            snapshot.mem_total as f64 / (1024.0 * 1024.0)
        ),
        _ => DASH.to_owned(),
    }
}

fn disk_label(snapshot: Option<&Snapshot>) -> String {
    let Some(snapshot) = snapshot else {
        return DASH.to_owned();
    };
    if snapshot.disk_total == 0 {
        return DASH.to_owned();
    }
    let total = snapshot.disk_total as f64 / GIB;
    let used = f64::from(snapshot.disk_used.clamp(0.0, 1.0)) * total;
    if total >= 1.0 {
        format!("{used:.0} / {total:.0} GiB")
    } else {
        format!("{:.0} / {:.0} MiB", used * 1024.0, total * 1024.0)
    }
}

fn network_label(wifi: Option<&WifiState>) -> String {
    match wifi {
        Some(state) => {
            let ip = state.ip.as_deref().unwrap_or(DASH);
            truncate_at_chars(&format!("{} · {ip}", state.ssid), 28).into_owned()
        }
        None => DASH.to_owned(),
    }
}

fn battery_label(battery: Option<u8>) -> String {
    match battery {
        Some(percent) => format!("{percent}%"),
        None => DASH.to_owned(),
    }
}

fn temp_label(temp_c: Option<f32>) -> String {
    match temp_c {
        Some(temp_c) => format!("{temp_c:.1} °C"),
        None => DASH.to_owned(),
    }
}

fn stat_card<'a>(
    label: &'a str,
    value: String,
    available: bool,
    theme: &Theme,
) -> Element<'a, Message> {
    let value_color = if available {
        theme.palette.fg
    } else {
        theme.palette.muted
    };

    card_width(
        column![
            text(label)
                .size(theme.text.size - 2.0)
                .color(theme.palette.muted),
            text(value).size(theme.text.size).color(value_color),
        ]
        .spacing(2),
        Length::Fill,
        theme,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_labels_clamp_and_fall_back() {
        assert_eq!(percent_label(None), DASH);
        assert_eq!(percent_label(Some(24.6)), "25%");
        assert_eq!(percent_label(Some(120.0)), "100%");
        assert_eq!(percent_label(Some(-3.0)), "0%");
    }

    #[test]
    fn memory_and_disk_labels_use_binary_units() {
        let snapshot = Snapshot {
            cpu: 25.0,
            mem_used: 12288000,
            mem_total: 16384000,
            disk_used: 0.25,
            disk_total: 200 * 1024 * 1024 * 1024,
            temp_c: Some(48.5),
        };
        assert_eq!(memory_label(Some(&snapshot)), "11.7 / 15.6 GiB");
        assert_eq!(disk_label(Some(&snapshot)), "50 / 200 GiB");
        assert_eq!(memory_label(None), DASH);
        assert_eq!(disk_label(None), DASH);
        let unknown = Snapshot {
            mem_total: 0,
            disk_total: 0,
            ..snapshot
        };
        assert_eq!(memory_label(Some(&unknown)), DASH);
        assert_eq!(disk_label(Some(&unknown)), DASH);
    }

    #[test]
    fn network_battery_and_temp_labels() {
        fn wifi(ssid: &str, ip: Option<&str>) -> WifiState {
            WifiState {
                ssid: ssid.to_owned(),
                strength: 70,
                secured: true,
                enabled: true,
                ip: ip.map(str::to_owned),
            }
        }

        assert_eq!(network_label(None), DASH);
        let home = wifi("home", Some("10.0.0.5"));
        assert_eq!(network_label(Some(&home)), "home · 10.0.0.5");
        let no_ip = wifi("home", None);
        assert_eq!(network_label(Some(&no_ip)), "home · —");
        let long = wifi("a-very-long-network-name", Some("192.168.100.200"));
        let long = network_label(Some(&long));
        assert!(long.ends_with('…'));
        assert!(long.chars().count() <= 28);
        assert_eq!(battery_label(None), DASH);
        assert_eq!(battery_label(Some(72)), "72%");
        assert_eq!(temp_label(None), DASH);
        assert_eq!(temp_label(Some(48.5)), "48.5 °C");
    }

    #[test]
    fn shortcuts_map_to_commands() {
        assert_eq!(
            Action::MuteMic.command(),
            &["pactl", "set-source-mute", "@DEFAULT_SOURCE@", "toggle"][..]
        );
        assert_eq!(Action::Btop.command(), &["btop"][..]);
        assert_eq!(Action::Network.command(), &["nm-connection-editor"][..]);
    }
}
