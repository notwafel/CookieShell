//! `checkupdates` polling for the About tab.
//!
//! The binary is optional and slow, so it runs through `tokio::process` with a
//! timeout and is never spawned again once it turns out to be missing.

use std::io;
use std::process::Stdio;
use std::time::Duration;

use futures::stream::{self, Stream};
use iced::Subscription;

use crate::app::Message;

use super::{UPDATES_REFRESH, parse_checkupdates};

/// A `checkupdates` slower than this is treated as unavailable.
const TIMEOUT: Duration = Duration::from_secs(60);

/// Result of one `checkupdates` attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Check {
    /// A run completed: the count, or `None` for a timeout or an error exit.
    Done(Option<u32>),
    /// The binary is not installed; stop trying.
    Missing,
}

/// Run `checkupdates` with a timeout; a missing binary, timeout or error exit
/// yields `None`.
pub(super) async fn check_updates(program: &str) -> Check {
    let output = tokio::process::Command::new(program)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .output();
    match tokio::time::timeout(TIMEOUT, output).await {
        Ok(Ok(output)) => {
            let count = parse_checkupdates(&String::from_utf8_lossy(&output.stdout));
            if exit_is_success(output.status.success(), output.status.code()) {
                Check::Done(Some(count))
            } else {
                tracing::warn!(status = %output.status, "checkupdates failed");
                Check::Done(None)
            }
        }
        Ok(Err(error)) if error.kind() == io::ErrorKind::NotFound => Check::Missing,
        Ok(Err(error)) => {
            tracing::warn!(%error, "checkupdates unavailable");
            Check::Done(None)
        }
        Err(_) => {
            tracing::warn!("checkupdates timed out");
            Check::Done(None)
        }
    }
}

/// A run counts when it exited 0, or 2, which `checkupdates` uses for
/// "nothing to update".
pub(super) fn exit_is_success(success: bool, code: Option<i32>) -> bool {
    success || code == Some(2)
}

/// Run `checkupdates` at startup and then every [`UPDATES_REFRESH`].
pub(super) fn subscription() -> Subscription<Message> {
    Subscription::run_with(Request, stream)
}

/// Subscription identity; nothing is configurable yet.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct Request;

#[derive(Debug, Default)]
struct State {
    /// The first run is immediate; later runs wait one refresh period.
    started: bool,
    /// `checkupdates` is not installed; never spawn it again.
    missing: bool,
}

fn stream(_request: &Request) -> impl Stream<Item = Message> + use<> {
    stream::unfold(State::default(), |mut state| async move {
        if state.started {
            tokio::time::sleep(UPDATES_REFRESH).await;
        }
        state.started = true;
        let value = if state.missing {
            None
        } else {
            match check_updates("checkupdates").await {
                Check::Done(count) => count,
                Check::Missing => {
                    state.missing = true;
                    None
                }
            }
        };
        Some((Message::HostUpdates(value), state))
    })
}
