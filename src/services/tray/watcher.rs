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

    /// Keep entries that are either new since `refs` or still resolved in
    /// `alive`, so an item registered mid-poll is not dropped.
    pub fn retain(&self, refs: &[(String, String)], alive: &[(String, String)]) {
        if let Ok(mut items) = self.items.lock() {
            items.retain(|entry| retained(entry, refs, alive));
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

/// Serves the watcher and, when owned, the bus-owner watch task; dropping it
/// aborts that task so a replaced subscription does not leave the name claimed.
pub struct OwnerGuard {
    task: Option<tokio::task::JoinHandle<()>>,
}

impl Drop for OwnerGuard {
    fn drop(&mut self) {
        if let Some(task) = self.task.take() {
            task.abort();
        }
    }
}

/// Serve the watcher interface and claim the name; `None` when another process
/// owns it (zbus reports that as `NameTaken`).
pub async fn claim(conn: &Connection, watcher: Watcher) -> zbus::Result<Option<OwnerGuard>> {
    conn.object_server()
        .at(WATCHER_PATH, watcher.clone())
        .await?;
    let reply = conn
        .request_name_with_flags(WATCHER_NAME, RequestNameFlags::DoNotQueue.into())
        .await;
    if !owns_name(reply)? {
        return Ok(None);
    }
    Ok(Some(spawn_unregister_watch(conn.clone(), watcher.watch)))
}

/// Map a `RequestName` reply to ownership; a taken name is not an error.
pub fn owns_name(reply: Result<RequestNameReply, zbus::Error>) -> zbus::Result<bool> {
    match reply {
        Ok(RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner) => Ok(true),
        Ok(_) => Ok(false),
        Err(zbus::Error::NameTaken) => Ok(false),
        Err(error) => Err(error),
    }
}

/// Emit `StatusNotifierItemUnregistered` when a registered item's bus name
/// loses its owner; the item list itself is pruned on the next poll.
fn spawn_unregister_watch(conn: Connection, watch: Watch) -> OwnerGuard {
    let task = tokio::spawn(async move {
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
            for entry in watch.unregister(&name) {
                if let Err(error) = emitter.status_notifier_item_unregistered(&entry).await {
                    tracing::warn!(%error, %entry, "cannot emit tray unregistration");
                }
            }
        }
    });
    OwnerGuard { task: Some(task) }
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

/// Keep an entry that either arrived after the snapshot or still answered.
pub fn retained(
    entry: &(String, String),
    refs: &[(String, String)],
    alive: &[(String, String)],
) -> bool {
    !refs.contains(entry) || alive.contains(entry)
}

#[cfg(test)]
#[path = "watcher_tests.rs"]
mod tests;
