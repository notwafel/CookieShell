//! Config file watcher: one debounced reload per save.
//!
//! The parent directory is watched because editors save by writing a sibling
//! and renaming it over the target; the file itself keeps no stable inode.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use futures::stream::{self, Stream};
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, error::TryRecvError};

use crate::app::Message;
use crate::config;

/// A burst of file events inside this window becomes one reload.
pub const DEBOUNCE: Duration = Duration::from_millis(250);

/// Coalesce a burst of events into one reload.
#[derive(Debug, Clone)]
pub struct Debouncer {
    window: Duration,
    last: Option<Instant>,
}

impl Debouncer {
    pub fn new(window: Duration) -> Self {
        Self { window, last: None }
    }

    /// Record an event at `at`.
    pub fn push(&mut self, at: Instant) {
        self.last = Some(at);
    }

    /// Whether the window since the last event has passed.
    pub fn ready(&self, at: Instant) -> bool {
        self.last
            .is_some_and(|last| at.duration_since(last) >= self.window)
    }

    /// When the current burst can be flushed; `None` before any event.
    pub fn deadline(&self) -> Option<Instant> {
        self.last.map(|last| last + self.window)
    }
}

/// Whether a filesystem event path is the config file itself.
///
/// A directory watch also reports temporary siblings from a rename-based save;
/// only the configured file name reloads.
pub fn is_config_path(event: &Path, config: &Path) -> bool {
    event.file_name() == config.file_name()
}

/// Debounced reload subscription for `path`.
pub fn subscription(path: PathBuf) -> iced::Subscription<Message> {
    iced::Subscription::run_with(path, stream)
}

/// Everything one reload needs to remember between events.
struct Watch {
    path: PathBuf,
    /// The watcher itself must stay alive for events to arrive.
    watcher: Option<(RecommendedWatcher, UnboundedReceiver<notify::Result<Event>>)>,
    debounce: Debouncer,
    /// Parse errors already logged; one line per distinct message.
    errors: HashSet<String>,
}

impl Watch {
    fn new(path: PathBuf) -> Self {
        Self {
            path,
            watcher: None,
            debounce: Debouncer::new(DEBOUNCE),
            errors: HashSet::new(),
        }
    }

    /// Start watching the config's parent directory; a failure is logged once
    /// and leaves the shell running without hot reload.
    fn start(&mut self) {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let mut watcher = match notify::recommended_watcher(sender(tx)) {
            Ok(watcher) => watcher,
            Err(error) => {
                tracing::warn!(%error, "cannot create the config watcher; hot reload is off");
                return;
            }
        };
        let dir = self
            .path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        if let Err(error) = watcher.watch(dir, RecursiveMode::NonRecursive) {
            tracing::warn!(
                %error,
                dir = %dir.display(),
                "cannot watch the config directory; hot reload is off"
            );
            return;
        }
        self.watcher = Some((watcher, rx));
    }
}

/// notify calls this on its own thread; an unbounded send never blocks it.
fn sender(
    tx: UnboundedSender<notify::Result<Event>>,
) -> impl FnMut(notify::Result<Event>) + Send + 'static {
    move |result| {
        let _ = tx.send(result);
    }
}

// `run_with` passes `&PathBuf`; the signature cannot be `&Path` here.
#[allow(clippy::ptr_arg)]
fn stream(path: &PathBuf) -> impl Stream<Item = Message> + use<> {
    let mut watch = Watch::new(path.clone());
    watch.start();
    stream::unfold(watch, |mut watch| async move {
        let (_, rx) = watch.watcher.as_mut()?;
        loop {
            // Wait for one event naming the config file.
            loop {
                match rx.recv().await? {
                    Ok(event) if event.paths.iter().any(|p| is_config_path(p, &watch.path)) => {
                        break;
                    }
                    Ok(_) => {}
                    Err(error) => tracing::warn!(%error, "config watch event failed"),
                }
            }
            watch.debounce.push(Instant::now());
            // Absorb the rest of the save's burst before reading the file.
            while let Some(deadline) = watch.debounce.deadline() {
                tokio::time::sleep_until(tokio::time::Instant::from_std(deadline)).await;
                let mut more = false;
                loop {
                    match rx.try_recv() {
                        Ok(Ok(event)) => {
                            if event.paths.iter().any(|p| is_config_path(p, &watch.path)) {
                                watch.debounce.push(Instant::now());
                                more = true;
                            }
                        }
                        Ok(Err(error)) => tracing::warn!(%error, "config watch event failed"),
                        Err(TryRecvError::Empty | TryRecvError::Disconnected) => break,
                    }
                }
                if !more && watch.debounce.ready(Instant::now()) {
                    break;
                }
            }
            match config::load(&watch.path) {
                Ok((cfg, warnings)) => {
                    for warning in warnings {
                        tracing::warn!("{warning}");
                    }
                    return Some((Message::ConfigReloaded(Box::new(cfg)), watch));
                }
                Err(error) => {
                    // The old config stays; the same message is logged once and
                    // the next save is awaited instead of retrying a broken file.
                    let message = error.to_string();
                    if watch.errors.insert(message.clone()) {
                        tracing::warn!("{message}");
                    }
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debounce_collapses_bursts() {
        let mut d = Debouncer::new(Duration::from_millis(250));
        let t0 = Instant::now();
        d.push(t0);
        d.push(t0 + Duration::from_millis(100));
        assert!(!d.ready(t0 + Duration::from_millis(300)));
        assert!(d.ready(t0 + Duration::from_millis(360)));
    }

    #[test]
    fn filters_events_by_file_name() {
        let config = Path::new("/home/u/.config/cookieshell/config.toml");
        assert!(is_config_path(
            Path::new("/home/u/.config/cookieshell/config.toml"),
            config
        ));
        assert!(!is_config_path(
            Path::new("/home/u/.config/cookieshell/config.toml~"),
            config
        ));
        assert!(!is_config_path(
            Path::new("/home/u/.config/cookieshell/.config.toml.swp"),
            config
        ));
        assert!(!is_config_path(
            Path::new("/home/u/.config/cookieshell/other.toml"),
            config
        ));
    }
}
