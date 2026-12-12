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

use super::bus::{bus_alive, item_signals, service_has_owner};
use super::icon::IconCache;
use super::item::read_item;
use super::watcher::{Host, OwnerGuard, Watch};
use super::{TrayMode, TrayState, WATCHER_NAME};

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
    /// `auto` already reported that another watcher owns the name.
    hidden: bool,
    /// Watcher interface and list; created with each connection so a retry
    /// serves the same list it subscribes to.
    watch: Option<(Watch, super::watcher::Watcher)>,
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
            hidden: false,
            watch: None,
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
                if let Err(error) = self.open().await {
                    self.warn(&error);
                    continue;
                }
            }

            if self.owner.is_none() {
                match self.claim().await {
                    Ok(true) => {}
                    Ok(false) => {
                        // Another watcher owns the name. Report the empty tray
                        // once and keep re-checking on the same connection, so
                        // we take over when it goes away instead of hiding until
                        // the shell restarts.
                        if !self.hidden {
                            self.hidden = true;
                            tracing::info!(
                                "tray: another StatusNotifierWatcher owns the name; tray hidden"
                            );
                        }
                        let state = TrayState {
                            mode: self.mode,
                            ..TrayState::default()
                        };
                        if self.last.as_ref() != Some(&state) {
                            return Some(self.emit(state));
                        }
                        tokio::time::sleep(RECONNECT).await;
                        continue;
                    }
                    Err(error) => {
                        self.warn(&error);
                        self.conn = None;
                        self.signals = None;
                        self.watch = None;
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
                    self.watch = None;
                }
            }
        }
    }

    /// Open the bus connection and the item-signal stream.
    async fn open(&mut self) -> zbus::Result<()> {
        let conn = Connection::session().await?;
        let signals = item_signals(&conn).await?;
        self.signals = Some(Box::pin(signals));
        self.watch = Some(Watch::new());
        self.conn = Some(conn);
        Ok(())
    }

    /// Become the watcher, or a host in `force` mode. `false` means another
    /// watcher owns the name.
    async fn claim(&mut self) -> zbus::Result<bool> {
        let Some(conn) = self.conn.clone() else {
            return Ok(false);
        };
        let Some((watch, watcher)) = self.watch.clone() else {
            return Ok(false);
        };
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
        self.warned = false;
        self.hidden = false;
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
            match read_item(&conn, service, path, &mut self.cache).await {
                Some(item) => {
                    alive.push((service.clone(), path.clone()));
                    items.push(item);
                }
                // One unreadable poll must not unregister a live item for good.
                None if service_has_owner(&conn, service).await => {
                    alive.push((service.clone(), path.clone()));
                }
                None => {}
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
