//! The `org.kde.StatusNotifierWatcher` service and its host-side client.
//!
//! CookieShell prefers to own the watcher so it can track items itself. When
//! another process owns the name it registers as a host and mirrors the
//! watcher's item list instead.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use tokio::sync::watch;
use zbus::fdo::{RequestNameFlags, RequestNameReply};
use zbus::message::Header;
use zbus::object_server::SignalEmitter;
use zbus::{Connection, Proxy};

use super::{ITEM_PATH, parse_registered, resolve_registration};

/// Well-known name of the watcher service.
pub const WATCHER_NAME: &str = "org.kde.StatusNotifierWatcher";
/// Object path of the watcher service.
pub const WATCHER_PATH: &str = "/StatusNotifierWatcher";

/// Shared registration list; the stream clones this handle.
#[derive(Clone)]
pub struct Watch {
    items: Arc<Mutex<Vec<(String, String)>>>,
    host: Arc<AtomicBool>,
    changed: watch::Sender<u64>,
}

impl Watch {
    /// A fresh list plus the interface object that owns it.
    pub fn new() -> (Self, Watcher) {
        let (changed, _receiver) = watch::channel(0u64);
        let watch = Self {
            items: Arc::new(Mutex::new(Vec::new())),
            host: Arc::new(AtomicBool::new(true)),
            changed,
        };
        (watch.clone(), Watcher { watch })
    }

    /// Wake the stream after a registration.
    pub fn subscribe(&self) -> watch::Receiver<u64> {
        self.changed.subscribe()
    }

    pub fn items(&self) -> Vec<(String, String)> {
        self.items
            .lock()
            .map(|items| items.clone())
            .unwrap_or_default()
    }

    /// Keep only entries that still resolved, so a vanished item is not
    /// re-read on every poll.
    pub fn retain(&self, alive: &[(String, String)]) {
        if let Ok(mut items) = self.items.lock() {
            items.retain(|entry| alive.contains(entry));
        }
    }

    /// Remove every entry of a vanished service and return their wire form.
    fn unregister(&self, service: &str) -> Vec<String> {
        let mut removed = Vec::new();
        if let Ok(mut items) = self.items.lock() {
            items.retain(|(entry_service, path)| {
                if entry_service == service {
                    removed.push(registered_entry(entry_service, path));
                    false
                } else {
                    true
                }
            });
        }
        if !removed.is_empty() {
            self.changed
                .send_modify(|revision| *revision = revision.wrapping_add(1));
        }
        removed
    }

    fn register(&self, service: &str, path: &str) {
        let entry = (service.to_owned(), path.to_owned());
        if let Ok(mut items) = self.items.lock() {
            if !items.contains(&entry) {
                items.push(entry);
            }
        }
        self.changed
            .send_modify(|revision| *revision = revision.wrapping_add(1));
    }
}

/// The watcher interface served at [`WATCHER_PATH`].
#[derive(Clone)]
pub struct Watcher {
    watch: Watch,
}

#[zbus::interface(name = "org.kde.StatusNotifierWatcher")]
impl Watcher {
    async fn register_status_notifier_item(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
        service: &str,
    ) -> zbus::fdo::Result<()> {
        let sender = header
            .sender()
            .map(|name| name.as_str().to_owned())
            .ok_or_else(|| zbus::fdo::Error::Failed("registration without a sender".to_owned()))?;
        let (service, path) = resolve_registration(service, &sender);
        self.watch.register(&service, &path);
        emitter
            .status_notifier_item_registered(&registered_entry(&service, &path))
            .await?;
        Ok(())
    }

    async fn register_status_notifier_host(&self, _service: &str) {
        self.watch
            .host
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }

    #[zbus(property)]
    fn registered_status_notifier_items(&self) -> Vec<String> {
        self.watch
            .items()
            .iter()
            .map(|(service, path)| registered_entry(service, path))
            .collect()
    }

    #[zbus(property)]
    fn is_status_notifier_host_registered(&self) -> bool {
        self.watch.host.load(std::sync::atomic::Ordering::Relaxed)
    }

    #[zbus(property)]
    fn protocol_version(&self) -> i32 {
        0
    }

    #[zbus(signal)]
    async fn status_notifier_item_registered(
        emitter: &SignalEmitter<'_>,
        service: &str,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn status_notifier_item_unregistered(
        emitter: &SignalEmitter<'_>,
        service: &str,
    ) -> zbus::Result<()>;
}

/// Serve the watcher interface and claim the name; `false` when another
/// process owns it.
pub async fn claim(conn: &Connection, watcher: Watcher) -> zbus::Result<bool> {
    conn.object_server()
        .at(WATCHER_PATH, watcher.clone())
        .await?;
    let reply = conn
        .request_name_with_flags(WATCHER_NAME, RequestNameFlags::DoNotQueue.into())
        .await?;
    let claimed = matches!(
        reply,
        RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner
    );
    if claimed {
        spawn_unregister_watch(conn.clone(), watcher);
    }
    Ok(claimed)
}

/// Emit `StatusNotifierItemUnregistered` when a registered item's bus name
/// loses its owner; the item list itself is pruned on the next poll.
fn spawn_unregister_watch(conn: Connection, watcher: Watcher) {
    tokio::spawn(async move {
        use futures::StreamExt;

        let proxy = match Proxy::new(
            &conn,
            "org.freedesktop.DBus",
            "/org/freedesktop/DBus",
            "org.freedesktop.DBus",
        )
        .await
        {
            Ok(proxy) => proxy,
            Err(error) => {
                tracing::warn!(%error, "cannot watch the bus for tray item owners");
                return;
            }
        };
        let mut signals = match proxy.receive_signal("NameOwnerChanged").await {
            Ok(signals) => signals,
            Err(error) => {
                tracing::warn!(%error, "cannot watch the bus for tray item owners");
                return;
            }
        };
        let Ok(emitter) = SignalEmitter::new(&conn, WATCHER_PATH) else {
            return;
        };
        while let Some(signal) = signals.next().await {
            let Ok((name, _old, new)) = signal.body().deserialize::<(String, String, String)>()
            else {
                continue;
            };
            if !new.is_empty() {
                continue;
            }
            for entry in watcher.watch.unregister(&name) {
                if let Err(error) = emitter.status_notifier_item_unregistered(&entry).await {
                    tracing::warn!(%error, %entry, "cannot emit tray unregistration");
                }
            }
        }
    });
}

/// A client of somebody else's watcher.
pub struct Host {
    proxy: Proxy<'static>,
}

impl Host {
    /// Register as a host and start mirroring the watcher's item list.
    pub async fn new(conn: &Connection) -> zbus::Result<Self> {
        let proxy =
            Proxy::new_owned(conn.clone(), WATCHER_NAME, WATCHER_PATH, WATCHER_NAME).await?;
        let unique = conn
            .unique_name()
            .map(|name| name.as_str().to_owned())
            .unwrap_or_default();
        proxy
            .call_method("RegisterStatusNotifierHost", &(unique.as_str(),))
            .await?;
        Ok(Self { proxy })
    }

    pub async fn items(&self) -> zbus::Result<Vec<(String, String)>> {
        let entries = self
            .proxy
            .get_property::<Vec<String>>("RegisteredStatusNotifierItems")
            .await?;
        Ok(entries
            .iter()
            .filter_map(|entry| parse_registered(entry))
            .collect())
    }
}

/// `service/path` form used in the watcher's item list and signals.
pub fn registered_entry(service: &str, path: &str) -> String {
    if path == ITEM_PATH {
        service.to_owned()
    } else {
        format!("{service}{path}")
    }
}
