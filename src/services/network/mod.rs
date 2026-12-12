//! WiFi state through NetworkManager over D-Bus.
//!
//! Signals cover radio and connection changes; a 5 s refresh catches fields
//! NetworkManager does not emit for. A missing bus or service keeps the last
//! good reading and retries every [`RECONNECT`].

use std::time::Duration;

use futures::StreamExt;
use futures::stream::{self, Stream};
use iced::Subscription;
use zbus::proxy::SignalStream;
use zbus::zvariant::OwnedObjectPath;
use zbus::{Connection, Proxy};

use crate::app::Message;
use crate::services::ServiceState;

/// Safety-net refresh while NetworkManager signals cover the rest.
pub const POLL: Duration = Duration::from_secs(5);
/// Delay before retrying a missing system bus or NetworkManager.
pub const RECONNECT: Duration = Duration::from_secs(2);

const NM: &str = "org.freedesktop.NetworkManager";
const NM_PATH: &str = "/org/freedesktop/NetworkManager";
const DEVICE: &str = "org.freedesktop.NetworkManager.Device";
const ACTIVE: &str = "org.freedesktop.NetworkManager.Connection.Active";
const WIRELESS: &str = "org.freedesktop.NetworkManager.Device.Wireless";
const AP: &str = "org.freedesktop.NetworkManager.AccessPoint";
const IP4: &str = "org.freedesktop.NetworkManager.IP4Config";
/// `NM_DEVICE_TYPE_WIFI`.
const DEVICE_TYPE_WIFI: u32 = 2;

/// The active WiFi connection, or the radio being off.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WifiState {
    /// SSID of the active connection; empty when none.
    pub ssid: String,
    /// Signal strength, 0–100.
    pub strength: u8,
    pub secured: bool,
    /// Whether the WiFi radio is enabled.
    pub enabled: bool,
    /// First IPv4 address of the active connection.
    pub ip: Option<String>,
}

/// Bars filled for a signal strength: 0, 1, 2, 3 or 4.
pub fn signal_bars(strength: u8) -> u8 {
    match strength {
        0 => 0,
        1..=20 => 1,
        21..=50 => 2,
        51..=80 => 3,
        _ => 4,
    }
}

/// SSID bytes as text; invalid UTF-8 becomes replacement characters.
pub fn decode_ssid(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// First four bytes of an address entry as dotted IPv4.
pub fn ipv4_from_address(bytes: &[u8]) -> Option<String> {
    match bytes {
        [a, b, c, d, ..] => Some(format!("{a}.{b}.{c}.{d}")),
        _ => None,
    }
}

/// Active connection of the first WiFi device that has one.
///
/// `(path, DeviceType, ActiveConnection)` triples; ethernet and VPN devices are
/// skipped, and `/` means the WiFi device is idle.
pub fn wifi_connection<'a>(devices: &[(&'a str, u32, &'a str)]) -> Option<&'a str> {
    devices
        .iter()
        .find(|(_, kind, active)| *kind == DEVICE_TYPE_WIFI && *active != "/")
        .map(|(_, _, active)| *active)
}

/// Watch NetworkManager; a missing bus yields `Unavailable`.
pub fn subscription() -> Subscription<Message> {
    Subscription::run(stream)
}

struct Client {
    nm: Proxy<'static>,
    signals: SignalStream<'static>,
}

impl Client {
    async fn connect() -> zbus::Result<Self> {
        let conn = Connection::system().await?;
        let nm = Proxy::new_owned(conn, NM, NM_PATH, NM).await?;
        let signals: SignalStream<'static> = nm.receive_signal("PropertiesChanged").await?;
        Ok(Self { nm, signals })
    }

    async fn read(&self) -> zbus::Result<WifiState> {
        let enabled: bool = self.nm.get_property("WirelessEnabled").await?;
        if !enabled {
            return Ok(WifiState::default());
        }

        let conn = self.nm.connection();
        let devices: Vec<OwnedObjectPath> = self.nm.get_property("Devices").await?;
        let mut entries = Vec::with_capacity(devices.len());
        for device in devices {
            // A device unplugged between `Devices` and this read must not take
            // the whole poll down; skip it and let the next poll see it gone.
            let Ok(proxy) = Proxy::new(conn, NM, device.as_str(), DEVICE).await else {
                continue;
            };
            let Ok(kind) = proxy.get_property::<u32>("DeviceType").await else {
                continue;
            };
            let Ok(active) = proxy
                .get_property::<OwnedObjectPath>("ActiveConnection")
                .await
            else {
                continue;
            };
            entries.push((device, kind, active));
        }
        let triples: Vec<(&str, u32, &str)> = entries
            .iter()
            .map(|(path, kind, active)| (path.as_str(), *kind, active.as_str()))
            .collect();

        let state = match wifi_connection(&triples) {
            Some(active) => self.active(active).await?,
            None => WifiState::default(),
        };
        Ok(WifiState {
            enabled: true,
            ..state
        })
    }

    async fn active(&self, connection: &str) -> zbus::Result<WifiState> {
        if connection == "/" {
            return Ok(WifiState::default());
        }
        let conn = self.nm.connection();
        let active = Proxy::new(conn, NM, connection, ACTIVE).await?;
        let Ok(device) = active
            .get_property::<OwnedObjectPath>("SpecificObject")
            .await
        else {
            return Ok(WifiState::default());
        };
        let ip4: OwnedObjectPath = active.get_property("Ip4Config").await.unwrap_or_default();

        let wireless = Proxy::new(conn, NM, device.as_str(), WIRELESS).await;
        let Ok(wireless) = wireless else {
            return Ok(WifiState::default());
        };
        let Ok(ap) = wireless
            .get_property::<OwnedObjectPath>("AccessPoint")
            .await
        else {
            return Ok(WifiState::default());
        };
        if ap.as_str() == "/" {
            return Ok(WifiState::default());
        }
        let Ok(point) = Proxy::new(conn, NM, ap.as_str(), AP).await else {
            return Ok(WifiState::default());
        };
        let strength: u8 = point.get_property("Strength").await.unwrap_or_default();
        let ssid: Vec<u8> = point.get_property("Ssid").await.unwrap_or_default();
        let flags: u32 = point.get_property("Flags").await.unwrap_or_default();
        let wpa: u32 = point.get_property("WpaFlags").await.unwrap_or_default();
        let rsn: u32 = point.get_property("RsnFlags").await.unwrap_or_default();

        Ok(WifiState {
            ssid: decode_ssid(&ssid),
            strength,
            secured: flags & 0x1 != 0 || wpa != 0 || rsn != 0,
            enabled: true,
            ip: self.ip4(conn, &ip4).await,
        })
    }

    async fn ip4(&self, conn: &Connection, config: &OwnedObjectPath) -> Option<String> {
        if config.as_str() == "/" {
            return None;
        }
        let proxy = Proxy::new(conn, NM, config.as_str(), IP4).await.ok()?;
        let addresses: Vec<Vec<u8>> = proxy.get_property("Addresses").await.ok()?;
        addresses.first().and_then(|entry| ipv4_from_address(entry))
    }
}

#[derive(Default)]
struct Poll {
    client: Option<Client>,
    last: Option<WifiState>,
    first: bool,
    warned: bool,
}

fn stream() -> impl Stream<Item = Message> + use<> {
    stream::unfold(Poll::default(), |mut poll| async move {
        if !poll.first {
            let mut lost = false;
            if let Some(client) = poll.client.as_mut() {
                tokio::select! {
                    _ = tokio::time::sleep(POLL) => {}
                    signal = client.signals.next() => {
                        lost = signal.is_none();
                    }
                }
            } else {
                tokio::time::sleep(RECONNECT).await;
            }
            if lost {
                poll.client = None;
            }
        }
        poll.first = false;

        if poll.client.is_none() {
            match Client::connect().await {
                Ok(client) => poll.client = Some(client),
                Err(error) => {
                    if !poll.warned {
                        tracing::warn!(%error, "cannot connect to NetworkManager");
                        poll.warned = true;
                    }
                    return Some((kept(poll.last.clone()), poll));
                }
            }
        }

        let read = match poll.client.as_ref() {
            Some(client) => Some(client.read().await),
            None => None,
        };
        let message = match read {
            Some(Ok(state)) => {
                poll.warned = false;
                poll.last = Some(state.clone());
                Message::Network(ServiceState::Ready(state))
            }
            Some(Err(error)) => {
                if !poll.warned {
                    tracing::warn!(%error, "cannot read the network state");
                    poll.warned = true;
                }
                poll.client = None;
                kept(poll.last.clone())
            }
            None => kept(poll.last.clone()),
        };
        Some((message, poll))
    })
}

/// Keep the last good reading while the service is down.
fn kept(last: Option<WifiState>) -> Message {
    match last {
        Some(state) => Message::Network(ServiceState::Ready(state)),
        None => unavailable(),
    }
}

fn unavailable() -> Message {
    Message::Network(ServiceState::Unavailable("NetworkManager is unavailable"))
}

#[cfg(test)]
mod tests;
