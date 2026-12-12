//! The tray stream: watcher ownership, polling and item reads.

use std::pin::Pin;
use std::time::Duration;

use futures::StreamExt;
use futures::stream::{self, Stream};
use iced::Subscription;
use tokio::sync::watch;
use zbus::Connection;

use crate::app::Message;
use crate::services::ServiceState;

use super::icon::IconCache;
use super::item::read_item;
use super::watcher::{Host, OwnerGuard, Watch};
use super::{ITEM_INTERFACE, TrayMode, TrayState, WATCHER_NAME};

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
    Watcher {
        watch: Watch,
        /// Dropping the stream aborts the bus-owner watch task.
        _guard: OwnerGuard,
    },
    Host(Host),
}

struct Tray {
    mode: TrayMode,
    conn: Option<Connection>,
    owner: Option<Owner>,
    changes: Option<watch::Receiver<u64>>,
    signals: Option<Pin<Box<zbus::MessageStream>>>,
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
            signals: None,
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
                    self.signals = None;
                }
            }
        }
    }

    async fn connect(&mut self) -> zbus::Result<bool> {
        let conn = Connection::session().await?;
        let signals = item_signals(&conn).await?;
        let (watch, watcher) = Watch::new();
        match super::watcher::claim(&conn, watcher).await? {
            Some(guard) => {
                self.changes = Some(watch.subscribe());
                self.owner = Some(Owner::Watcher {
                    watch,
                    _guard: guard,
                });
            }
            None if self.mode == TrayMode::Force => {
                self.owner = Some(Owner::Host(Host::new(&conn).await?));
            }
            None => return Ok(false),
        }
        self.signals = Some(Box::pin(signals));
        self.conn = Some(conn);
        self.warned = false;
        Ok(true)
    }

    /// Wake on a registration, an item signal, or after the safety-net poll.
    async fn wait(&mut self) {
        let sleep = tokio::time::sleep(POLL);
        tokio::pin!(sleep);
        let changes = self.changes.as_mut();
        let signals = self.signals.as_mut();
        match (changes, signals) {
            (Some(changes), Some(signals)) => {
                tokio::select! {
                    _ = &mut sleep => {}
                    _ = changes.changed() => {}
                    signal = signals.next() => self.on_signal(signal),
                }
            }
            (Some(changes), None) => {
                tokio::select! {
                    _ = &mut sleep => {}
                    _ = changes.changed() => {}
                }
            }
            (None, Some(signals)) => {
                tokio::select! {
                    _ = &mut sleep => {}
                    signal = signals.next() => self.on_signal(signal),
                }
            }
            (None, None) => sleep.await,
        }
    }

    /// A `NewIcon` makes the cached themed icon stale.
    fn on_signal(&mut self, signal: Option<Result<zbus::Message, zbus::Error>>) {
        let Some(Ok(signal)) = signal else {
            return;
        };
        if signal
            .header()
            .member()
            .is_some_and(|member| member.as_str() == "NewIcon")
        {
            self.cache.clear();
        }
    }

    async fn read(&mut self) -> Option<TrayState> {
        let conn = self.conn.clone()?;
        let refs = match &self.owner {
            Some(Owner::Watcher { watch, .. }) => watch.items(),
            Some(Owner::Host(host)) => match host.items().await {
                Ok(refs) => refs,
                Err(_) => return None,
            },
            None => return None,
        };
        let mut items = Vec::with_capacity(refs.len());
        let mut alive = Vec::with_capacity(refs.len());
        for (service, path) in &refs {
            if let Some(item) = read_item(&conn, service, path, &mut self.cache).await {
                alive.push((service.clone(), path.clone()));
                items.push(item);
            }
        }
        // A dead bus with no items is invisible in the reads, so probe it.
        if (refs.is_empty() || alive.is_empty()) && !bus_alive(&conn).await {
            return None;
        }
        if let Some(Owner::Watcher { watch, .. }) = &self.owner {
            watch.retain(&refs, &alive);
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

/// Signals that mean an item's rendered state changed; every item interface
/// uses the same names, so one rule covers all items.
async fn item_signals(conn: &Connection) -> zbus::Result<zbus::MessageStream> {
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface(ITEM_INTERFACE)?
        .build();
    zbus::MessageStream::for_match_rule(rule, conn, Some(64)).await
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
