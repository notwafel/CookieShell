//! Config file watcher: one debounced reload per save.
//!
//! The parent directory is watched because editors save by writing a sibling
//! and renaming it over the target; the file itself keeps no stable inode.
//! When that directory does not exist yet, the nearest existing ancestor is
//! watched and the watch moves down once the directory appears.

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

/// Nearest ancestor of `path` that `exists` accepts.
///
/// A fresh install may start before the config directory exists; watching an
/// ancestor keeps the shell alive until the directory is created.
fn existing_ancestor(path: &Path, exists: impl Fn(&Path) -> bool) -> PathBuf {
    let mut current = path;
    while !exists(current) {
        match current.parent() {
            Some(parent) if parent != current => current = parent,
            _ => break,
        }
    }
    current.to_path_buf()
}

/// Whether an event should trigger a reload.
///
/// Either the config file changed, or an ancestor of its directory appeared
/// (which may be the directory itself).
fn is_relevant(event: &Path, config: &Path, dir: &Path) -> bool {
    is_config_path(event, config) || dir.starts_with(event)
}

/// Debounced reload subscription for `path`.
pub fn subscription(path: PathBuf) -> iced::Subscription<Message> {
    iced::Subscription::run_with(path, stream)
}

/// Everything one reload needs to remember between events.
struct Watch {
    path: PathBuf,
    /// The directory whose contents decide a reload.
    dir: PathBuf,
    /// The directory actually watched; an ancestor of `dir` while it is absent.
    root: PathBuf,
    /// The watcher itself must stay alive for events to arrive.
    watcher: Option<(RecommendedWatcher, UnboundedReceiver<notify::Result<Event>>)>,
    debounce: Debouncer,
    /// Parse errors already logged; one line per distinct message.
    errors: HashSet<String>,
}

impl Watch {
    fn new(path: PathBuf) -> Self {
        let dir = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
            .to_path_buf();
        Self {
            path,
            root: dir.clone(),
            dir,
            watcher: None,
            debounce: Debouncer::new(DEBOUNCE),
            errors: HashSet::new(),
        }
    }

    /// Watch `dir`, walking up to an existing ancestor when it is missing; a
    /// genuine failure is logged once and leaves the shell without hot reload.
    fn start(&mut self) {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let mut watcher = match notify::recommended_watcher(sender(tx)) {
            Ok(watcher) => watcher,
            Err(error) => {
                tracing::warn!(%error, "cannot create the config watcher; hot reload is off");
                return;
            }
        };
        self.root = existing_ancestor(&self.dir, |candidate| candidate.exists());
        loop {
            match watcher.watch(&self.root, RecursiveMode::NonRecursive) {
                Ok(()) => break,
                Err(error) => {
                    let Some(parent) = self.root.parent().filter(|parent| *parent != self.root)
                    else {
                        tracing::warn!(
                            %error,
                            dir = %self.dir.display(),
                            "cannot watch the config directory; hot reload is off"
                        );
                        return;
                    };
                    self.root = parent.to_path_buf();
                }
            }
        }
        self.watcher = Some((watcher, rx));
    }
}

/// Move the watch down to `dir` once it exists.
fn advance(watcher: &mut RecommendedWatcher, dir: &Path, root: &mut PathBuf) {
    if *root == dir {
        return;
    }
    let next = existing_ancestor(dir, |candidate| candidate.exists());
    if next == *root {
        return;
    }
    match watcher.watch(&next, RecursiveMode::NonRecursive) {
        Ok(()) => *root = next,
        Err(error) => tracing::warn!(
            %error,
            dir = %next.display(),
            "cannot watch the config directory yet; keeping the parent watch"
        ),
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
        let (watcher, rx) = watch.watcher.as_mut()?;
        loop {
            // Wait for one event that can change the config.
            loop {
                match rx.recv().await? {
                    Ok(event) => {
                        advance(watcher, &watch.dir, &mut watch.root);
                        if event
                            .paths
                            .iter()
                            .any(|p| is_relevant(p, &watch.path, &watch.dir))
                        {
                            break;
                        }
                    }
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
                            advance(watcher, &watch.dir, &mut watch.root);
                            if event
                                .paths
                                .iter()
                                .any(|p| is_relevant(p, &watch.path, &watch.dir))
                            {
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
                    // A later save may repeat an old typo; warn again.
                    watch.errors.clear();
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
mod tests;
