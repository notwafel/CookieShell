//! The tray stream: watcher ownership, polling and item reads.

use std::time::Duration;

use futures::stream::{self, Stream};
use iced::Subscription;
use tokio::sync::watch;
use zbus::Connection;
use zbus::zvariant::OwnedObjectPath;

use crate::app::Message;
use crate::services::ServiceState;

use super::icon::{self, IconCache};
use super::watcher::{Host, Watch};
use super::{ITEM_INTERFACE, TrayItem, TrayMode, TrayState, WATCHER_NAME};

/// Safety-net poll while the watcher's signals cover registrations.
pub const POLL: Duration = Duration::from_secs(2);
/// Delay before retrying a missing session bus.
const RECONNECT: Duration = Duration::from_secs(2);

/// Watch the tray while the bar runs.
pub fn subscription(mode: TrayMode) -> Subscription<Message> {
    Subscription::run_with(mode, stream)
}

fn stream(mode: &TrayMode) -> impl Stream<Item = Message> + use<> {
    let mode = *mode;
    stream::unfold(Tray::new(mode), |mut tray| async move {
        tray.next().await.map(|message| (message, tray))
    })
}

/// Who owns the item list: us or somebody else's watcher.
enum Owner {
    Watcher(Watch),
    Host(Host),
}

struct Tray {
    mode: TrayMode,
    conn: Option<Connection>,
    owner: Option<Owner>,
    changes: Option<watch::Receiver<u64>>,
    cache: IconCache,
    last: Option<TrayState>,
    first: bool,
    warned: bool,
    done: bool,
}

impl Tray {
    fn new(mode: TrayMode) -> Self {
        Self {
            mode,
            conn: None,
            owner: None,
            changes: None,
            cache: IconCache::new(),
            last: None,
            first: true,
            warned: false,
            done: false,
        }
    }

    /// Next state change; `None` ends the stream (tray off or hidden).
    async fn next(&mut self) -> Option<Message> {
        if self.done {
            return None;
        }
        if self.mode == TrayMode::Off {
            self.done = true;
            return Some(self.emit(TrayState {
                mode: self.mode,
                ..TrayState::default()
            }));
        }

        loop {
            if self.conn.is_none() {
                if !self.first {
                    tokio::time::sleep(RECONNECT).await;
                }
                self.first = false;
                match self.connect().await {
                    Ok(true) => {}
                    Ok(false) => {
                        tracing::info!(
                            "tray: another StatusNotifierWatcher owns the name; tray hidden"
                        );
                        self.done = true;
                        return Some(self.emit(TrayState {
                            mode: self.mode,
                            ..TrayState::default()
                        }));
                    }
                    Err(error) => {
                        self.warn(&error);
                        continue;
                    }
                }
            }

            self.wait().await;
            match self.read().await {
                Some(state) => {
                    if self.last.as_ref() != Some(&state) {
                        return Some(self.emit(state));
                    }
                }
                None => {
                    // Every item stopped answering: the connection is stale.
                    self.conn = None;
                    self.owner = None;
                    self.changes = None;
                }
            }
        }
    }

    async fn connect(&mut self) -> zbus::Result<bool> {
        let conn = Connection::session().await?;
        let (watch, watcher) = Watch::new();
        if super::watcher::claim(&conn, watcher).await? {
            self.changes = Some(watch.subscribe());
            self.owner = Some(Owner::Watcher(watch));
        } else if self.mode == TrayMode::Force {
            self.owner = Some(Owner::Host(Host::new(&conn).await?));
        } else {
            return Ok(false);
        }
        self.conn = Some(conn);
        self.warned = false;
        Ok(true)
    }

    /// Wake on a registration or after the safety-net poll.
    async fn wait(&mut self) {
        let sleep = tokio::time::sleep(POLL);
        tokio::pin!(sleep);
        match self.changes.as_mut() {
            Some(changes) => {
                tokio::select! {
                    _ = &mut sleep => {}
                    _ = changes.changed() => {}
                }
            }
            None => sleep.await,
        }
    }

    async fn read(&mut self) -> Option<TrayState> {
        let conn = self.conn.clone()?;
        let refs = match &self.owner {
            Some(Owner::Watcher(watch)) => watch.items(),
            Some(Owner::Host(host)) => match host.items().await {
                Ok(refs) => refs,
                Err(_) => return None,
            },
            None => return None,
        };
        let mut items = Vec::with_capacity(refs.len());
        let mut alive = Vec::with_capacity(refs.len());
        let registered = !refs.is_empty();
        for (service, path) in refs {
            if let Some(item) = read_item(&conn, &service, &path, &mut self.cache).await {
                alive.push((service, path));
                items.push(item);
            }
        }
        // Nothing answered although items were registered: either the bus died
        // (reconnect) or every item really is gone (drop them).
        if registered && alive.is_empty() && !bus_alive(&conn).await {
            return None;
        }
        if let Some(Owner::Watcher(watch)) = &self.owner {
            watch.retain(&alive);
        }
        Some(TrayState {
            mode: self.mode,
            items,
            watcher_owner: Some(WATCHER_NAME.to_owned()),
        })
    }

    fn emit(&mut self, state: TrayState) -> Message {
        self.last = Some(state.clone());
        Message::Tray(ServiceState::Ready(state))
    }

    fn warn(&mut self, error: &zbus::Error) {
        if !self.warned {
            tracing::warn!(%error, "cannot connect to the session bus for the tray");
            self.warned = true;
        }
    }
}

/// Probe the bus before deciding that the item list, not the connection, is
/// empty.
async fn bus_alive(conn: &Connection) -> bool {
    match zbus::Proxy::new(
        conn,
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
    )
    .await
    {
        Ok(proxy) => proxy.call_method("GetId", &()).await.is_ok(),
        Err(_) => false,
    }
}

/// Read one item's title, status, menu and icon.
async fn read_item(
    conn: &Connection,
    service: &str,
    path: &str,
    cache: &mut IconCache,
) -> Option<TrayItem> {
    let proxy = zbus::Proxy::new_owned(
        conn.clone(),
        service.to_owned(),
        path.to_owned(),
        ITEM_INTERFACE,
    )
    .await
    .ok()?;
    let title = proxy.get_property::<String>("Title").await.ok()?;
    let status = proxy
        .get_property::<String>("Status")
        .await
        .unwrap_or_default();
    let menu = proxy
        .get_property::<OwnedObjectPath>("Menu")
        .await
        .ok()
        .filter(|path| path.as_str() != "/");
    let pixmaps = proxy
        .get_property::<Vec<(i32, i32, Vec<u8>)>>("IconPixmap")
        .await
        .unwrap_or_default();
    let icon = if pixmaps.is_empty() {
        let name = proxy
            .get_property::<String>("IconName")
            .await
            .unwrap_or_default();
        cache.get(service, &name)
    } else {
        icon::pixmap_icon(&pixmaps)
    };
    Some(TrayItem {
        service: service.to_owned(),
        path: path.to_owned(),
        title,
        status,
        icon,
        menu_path: menu,
    })
}
