//! Bluetooth adapter and devices through BlueZ over D-Bus.
//!
//! Only the adapter power is rendered today; the device list is kept for a
//! later menu. A missing bus or service retries every [`RECONNECT`].

use std::collections::HashMap;
use std::time::Duration;

use futures::StreamExt;
use futures::stream::{self, Stream};
use iced::Subscription;
use zbus::message::Type;
use zbus::zvariant::{OwnedObjectPath, OwnedValue};
use zbus::{Connection, MatchRule, MessageStream, Proxy};

use crate::app::Message;
use crate::services::ServiceState;

/// Delay before retrying a missing system bus or BlueZ.
pub const RECONNECT: Duration = Duration::from_secs(2);

const BLUEZ: &str = "org.bluez";
const OBJECT_MANAGER: &str = "org.freedesktop.DBus.ObjectManager";

/// One known device; the device list is not rendered yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BtDevice {
    pub name: String,
    pub connected: bool,
}

/// Adapter power and the devices BlueZ knows about.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BtState {
    /// Whether any adapter is powered.
    pub enabled: bool,
    pub devices: Vec<BtDevice>,
}

/// `ObjectManager.GetManagedObjects`: path → interface → property.
pub type ManagedObjects = HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>>;

/// Summarize managed objects into adapter power and the device list.
pub fn from_objects(objects: &ManagedObjects) -> BtState {
    let mut enabled = false;
    let mut devices = Vec::new();
    for interfaces in objects.values() {
        if let Some(adapter) = interfaces.get("org.bluez.Adapter1") {
            enabled |= bool_prop(adapter, "Powered").unwrap_or(false);
        }
        if let Some(device) = interfaces.get("org.bluez.Device1") {
            let name = string_prop(device, "Alias")
                .or_else(|| string_prop(device, "Name"))
                .unwrap_or_default();
            let connected = bool_prop(device, "Connected").unwrap_or(false);
            devices.push(BtDevice { name, connected });
        }
    }
    devices.sort_by(|left, right| left.name.cmp(&right.name));
    BtState { enabled, devices }
}

/// Watch BlueZ; a missing bus yields `Unavailable`.
pub fn subscription() -> Subscription<Message> {
    Subscription::run(stream)
}

fn bool_prop(properties: &HashMap<String, OwnedValue>, key: &str) -> Option<bool> {
    bool::try_from(properties.get(key)?.clone()).ok()
}

fn string_prop(properties: &HashMap<String, OwnedValue>, key: &str) -> Option<String> {
    String::try_from(properties.get(key)?.clone()).ok()
}

struct Client {
    manager: Proxy<'static>,
    properties: MessageStream,
    added: MessageStream,
    removed: MessageStream,
}

impl Client {
    async fn connect() -> zbus::Result<Self> {
        let conn = Connection::system().await?;
        let manager = Proxy::new_owned(conn.clone(), BLUEZ, "/", OBJECT_MANAGER).await?;
        let properties = MessageStream::for_match_rule(
            MatchRule::builder()
                .msg_type(Type::Signal)
                .interface("org.freedesktop.DBus.Properties")?
                .member("PropertiesChanged")?
                .path_namespace("/org/bluez")?
                .build(),
            &conn,
            Some(16),
        )
        .await?;
        let added = MessageStream::for_match_rule(
            MatchRule::builder()
                .msg_type(Type::Signal)
                .interface(OBJECT_MANAGER)?
                .member("InterfacesAdded")?
                .path("/")?
                .build(),
            &conn,
            Some(16),
        )
        .await?;
        let removed = MessageStream::for_match_rule(
            MatchRule::builder()
                .msg_type(Type::Signal)
                .interface(OBJECT_MANAGER)?
                .member("InterfacesRemoved")?
                .path("/")?
                .build(),
            &conn,
            Some(16),
        )
        .await?;
        Ok(Self {
            manager,
            properties,
            added,
            removed,
        })
    }

    async fn read(&self) -> zbus::Result<BtState> {
        let reply = self.manager.call_method("GetManagedObjects", &()).await?;
        let objects: ManagedObjects = reply.body().deserialize()?;
        Ok(from_objects(&objects))
    }
}

#[derive(Default)]
struct Poll {
    client: Option<Client>,
    first: bool,
    warned: bool,
}

fn stream() -> impl Stream<Item = Message> + use<> {
    stream::unfold(Poll::default(), |mut poll| async move {
        if !poll.first {
            let mut lost = false;
            if let Some(client) = poll.client.as_mut() {
                tokio::select! {
                    signal = client.properties.next() => lost = ended(signal),
                    signal = client.added.next() => lost = ended(signal),
                    signal = client.removed.next() => lost = ended(signal),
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
                        tracing::warn!(%error, "cannot connect to BlueZ");
                        poll.warned = true;
                    }
                    return Some((unavailable(), poll));
                }
            }
        }

        let message = match poll.client.as_ref() {
            Some(client) => match client.read().await {
                Ok(state) => {
                    poll.warned = false;
                    Message::Bluetooth(ServiceState::Ready(state))
                }
                Err(error) => {
                    if !poll.warned {
                        tracing::warn!(%error, "cannot read the bluetooth state");
                        poll.warned = true;
                    }
                    poll.client = None;
                    unavailable()
                }
            },
            None => unavailable(),
        };
        Some((message, poll))
    })
}

/// Whether a signal stream finished or failed, so the connection is stale.
fn ended(signal: Option<zbus::Result<zbus::Message>>) -> bool {
    !matches!(signal, Some(Ok(_)))
}

fn unavailable() -> Message {
    Message::Bluetooth(ServiceState::Unavailable("BlueZ is unavailable"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbus::zvariant::Value;

    fn value<T: Into<Value<'static>>>(value: T) -> OwnedValue {
        OwnedValue::try_from(value.into()).unwrap()
    }

    fn object(
        interfaces: &[(&str, &[(&str, OwnedValue)])],
    ) -> HashMap<String, HashMap<String, OwnedValue>> {
        interfaces
            .iter()
            .map(|(name, properties)| {
                (
                    (*name).to_owned(),
                    properties
                        .iter()
                        .map(|(key, value)| ((*key).to_owned(), value.clone()))
                        .collect(),
                )
            })
            .collect()
    }

    fn path(path: &str) -> OwnedObjectPath {
        OwnedObjectPath::try_from(path).unwrap()
    }

    #[test]
    fn reads_the_adapter_and_devices() {
        let objects = HashMap::from([
            (
                path("/org/bluez/hci0"),
                object(&[("org.bluez.Adapter1", &[("Powered", value(true))])]),
            ),
            (
                path("/org/bluez/hci0/dev_AA"),
                object(&[(
                    "org.bluez.Device1",
                    &[("Alias", value("Headphones")), ("Connected", value(true))],
                )]),
            ),
            (
                path("/org/bluez/hci0/dev_BB"),
                object(&[(
                    "org.bluez.Device1",
                    &[("Name", value("Keyboard")), ("Connected", value(false))],
                )]),
            ),
        ]);
        let state = from_objects(&objects);
        assert!(state.enabled);
        assert_eq!(
            state.devices,
            vec![
                BtDevice {
                    name: "Headphones".to_owned(),
                    connected: true,
                },
                BtDevice {
                    name: "Keyboard".to_owned(),
                    connected: false,
                },
            ]
        );
    }

    #[test]
    fn tolerates_missing_properties() {
        let objects = HashMap::from([(
            path("/org/bluez/hci0"),
            object(&[("org.bluez.Adapter1", &[])]),
        )]);
        let state = from_objects(&objects);
        assert!(!state.enabled);
        assert!(state.devices.is_empty());

        let other = HashMap::from([(
            path("/org/bluez/hci0"),
            object(&[("org.bluez.Agent1", &[])]),
        )]);
        assert_eq!(from_objects(&other), BtState::default());
    }
}
