//! Status Notifier host: item discovery, icons and the tray state stream.
//!
//! CookieShell either claims `org.kde.StatusNotifierWatcher` itself or, when
//! another process owns the name, registers as a host. Items are polled on a
//! short interval; the stream emits the whole state only when it changes.

mod bus;
pub mod dbusmenu;
mod host;
mod icon;
mod item;
mod watcher;

use zbus::zvariant::OwnedObjectPath;

pub use host::subscription;
pub use icon::Icon;
pub use watcher::{WATCHER_NAME, WATCHER_PATH};

/// Interface every tray item implements.
pub const ITEM_INTERFACE: &str = "org.kde.StatusNotifierItem";
/// Object path assumed when a registration names only a bus name.
pub const ITEM_PATH: &str = "/StatusNotifierItem";

/// How the tray interacts with the watcher name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TrayMode {
    /// Claim the watcher when the name is free, otherwise stay hidden.
    #[default]
    Auto,
    /// Claim the watcher, or register as a host when the name is taken.
    Force,
    /// Do nothing.
    Off,
}

impl TrayMode {
    pub fn parse(value: &str) -> Self {
        match value {
            "force" => Self::Force,
            "off" => Self::Off,
            _ => Self::Auto,
        }
    }
}

/// One registered item, as rendered by the bar and the menus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayItem {
    pub service: String,
    pub path: String,
    pub title: String,
    pub status: String,
    pub icon: Option<Icon>,
    pub menu_path: Option<OwnedObjectPath>,
}

/// Everything the tray contributes to the UI.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TrayState {
    pub mode: TrayMode,
    pub items: Vec<TrayItem>,
    /// Bus name that owns the watcher; `None` when the tray is off.
    pub watcher_owner: Option<String>,
}

/// Resolve a `RegisterStatusNotifierItem` argument into `(service, path)`.
///
/// An object path refers to the caller's unique name; anything else is a bus
/// name with the standard item path.
pub fn resolve_registration(argument: &str, sender: &str) -> (String, String) {
    if argument.starts_with('/') {
        (sender.to_owned(), argument.to_owned())
    } else if argument.is_empty() {
        (sender.to_owned(), ITEM_PATH.to_owned())
    } else {
        (argument.to_owned(), ITEM_PATH.to_owned())
    }
}

/// Split a `RegisteredStatusNotifierItems` entry into `(service, path)`.
pub fn parse_registered(entry: &str) -> Option<(String, String)> {
    if entry.is_empty() {
        return None;
    }
    match entry.find('/') {
        Some(index) if index > 0 => Some((entry[..index].to_owned(), entry[index..].to_owned())),
        Some(_) => None,
        None => Some((entry.to_owned(), ITEM_PATH.to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_argument_uses_the_sender_unique_name() {
        assert_eq!(
            resolve_registration("/org/ayatana/NotificationItem/app", ":1.42"),
            (
                ":1.42".to_owned(),
                "/org/ayatana/NotificationItem/app".to_owned()
            )
        );
    }

    #[test]
    fn a_name_argument_uses_the_standard_item_path() {
        assert_eq!(
            resolve_registration("org.kde.StatusNotifierItem-123-1", ":1.7"),
            (
                "org.kde.StatusNotifierItem-123-1".to_owned(),
                ITEM_PATH.to_owned()
            )
        );
    }

    #[test]
    fn registered_entries_split_into_service_and_path() {
        assert_eq!(
            parse_registered(":1.42/StatusNotifierItem"),
            Some((":1.42".to_owned(), ITEM_PATH.to_owned()))
        );
        assert_eq!(
            parse_registered("org.kde.StatusNotifierItem-1-1"),
            Some((
                "org.kde.StatusNotifierItem-1-1".to_owned(),
                ITEM_PATH.to_owned()
            ))
        );
        assert_eq!(parse_registered(""), None);
    }
}
