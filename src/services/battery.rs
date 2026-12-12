//! Battery percentage and charging state from `/sys/class/power_supply`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use futures::stream::{self, Stream};
use iced::Subscription;

use crate::app::Message;
use crate::services::ServiceState;

/// Time between two battery polls.
pub const POLL: Duration = Duration::from_secs(30);

const SUPPLY_ROOT: &str = "/sys/class/power_supply";

/// One battery reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryState {
    /// Charge in percent, 0–100.
    pub percent: u8,
    pub charging: bool,
}

/// Parse a `capacity` file; values outside 0–100 are rejected.
pub fn parse_capacity(input: &str) -> Option<u8> {
    input
        .trim()
        .parse::<u8>()
        .ok()
        .filter(|percent| *percent <= 100)
}

/// Whether a `status` file means the battery is charging.
pub fn parse_status(input: &str) -> bool {
    input.trim().eq_ignore_ascii_case("Charging")
}

/// First readable `BAT*` supply under `root`.
pub fn read_at(root: &Path) -> Option<BatteryState> {
    let mut batteries: Vec<PathBuf> = std::fs::read_dir(root)
        .ok()?
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("BAT"))
        .map(|entry| entry.path())
        .collect();
    batteries.sort();

    batteries.into_iter().find_map(|dir| {
        let percent = std::fs::read_to_string(dir.join("capacity")).ok()?;
        let percent = parse_capacity(&percent)?;
        let charging = std::fs::read_to_string(dir.join("status"))
            .ok()
            .is_some_and(|status| parse_status(&status));
        Some(BatteryState { percent, charging })
    })
}

/// Poll while the bar is visible; no battery means `Unavailable`.
pub fn subscription() -> Subscription<Message> {
    Subscription::run(stream)
}

fn stream() -> impl Stream<Item = Message> + use<> {
    stream::unfold(true, |first| async move {
        if !first {
            tokio::time::sleep(POLL).await;
        }
        let message = match read_at(Path::new(SUPPLY_ROOT)) {
            Some(state) => Message::Battery(ServiceState::Ready(state)),
            None => Message::Battery(ServiceState::Unavailable("no battery")),
        };
        Some((message, false))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn battery_parses_sysfs() {
        assert_eq!(parse_capacity("87\n"), Some(87));
        assert!(parse_status("Charging\n"));
        assert!(!parse_status("Discharging\n"));
    }

    #[test]
    fn battery_rejects_bad_capacity() {
        assert_eq!(parse_capacity(""), None);
        assert_eq!(parse_capacity("abc"), None);
        assert_eq!(parse_capacity("101"), None);
        assert_eq!(parse_capacity("0"), Some(0));
        assert_eq!(parse_capacity("100"), Some(100));
    }

    #[test]
    fn battery_status_is_case_insensitive() {
        assert!(parse_status("charging"));
        assert!(!parse_status("Full"));
        assert!(!parse_status("Not charging"));
    }

    #[test]
    fn battery_reads_the_first_supply() {
        let dir = tempfile::tempdir().unwrap();
        let bat = dir.path().join("BAT1");
        std::fs::create_dir(&bat).unwrap();
        std::fs::write(bat.join("capacity"), "42\n").unwrap();
        std::fs::write(bat.join("status"), "Charging\n").unwrap();
        assert_eq!(
            read_at(dir.path()),
            Some(BatteryState {
                percent: 42,
                charging: true,
            })
        );
        assert_eq!(read_at(&dir.path().join("absent")), None);
    }
}
