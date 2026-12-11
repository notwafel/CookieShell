//! Default sink and source volume through `wpctl`.
//!
//! Polling is one `wpctl` process per second while the bar is visible:
//!
//! shortcut: two process forks per second (sink and source) is cheap enough
//! for a bar; move to a PipeWire event stream if idle power shows it.

use std::process::Stdio;
use std::time::{Duration, Instant};

use futures::stream::{self, Stream};
use iced::Subscription;

use crate::app::Message;
use crate::services::ServiceState;

/// Time between two polls.
pub const POLL: Duration = Duration::from_secs(1);
/// A `wpctl` run slower than this is treated as a failure.
pub const TIMEOUT: Duration = Duration::from_secs(1);
/// Minimum gap between two scroll steps, so a trackpad does not spam `wpctl`.
pub const STEP_DEBOUNCE: Duration = Duration::from_millis(40);

/// Default sink and source state in one poll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioState {
    /// Sink volume in percent, 0–100.
    pub volume: u8,
    pub muted: bool,
    /// Source volume in percent, 0–100; 0 when there is no default source.
    pub mic_volume: u8,
    pub mic_muted: bool,
}

/// Why a `wpctl` call did not produce a reading.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("cannot run wpctl: {0}")]
    Spawn(#[from] std::io::Error),
    #[error("wpctl did not answer in time")]
    Timeout,
    #[error("wpctl exited with {0}")]
    Status(std::process::ExitStatus),
    #[error("wpctl output is not UTF-8")]
    Utf8,
    #[error("unexpected wpctl output")]
    Parse,
}

/// Parse `wpctl get-volume` output into `(percent, muted)`.
pub fn parse_wpctl_volume(input: &str) -> Option<(u8, bool)> {
    let rest = input.trim().strip_prefix("Volume:")?;
    let muted = rest.contains("[MUTED]");
    let value = rest.split_whitespace().next()?.parse::<f64>().ok()?;
    if !value.is_finite() {
        return None;
    }
    Some(((value * 100.0).round().clamp(0.0, 100.0) as u8, muted))
}

/// Clamp a requested volume to the range `wpctl` accepts.
pub fn clamp_volume(volume: u8) -> u8 {
    volume.min(100)
}

/// Move `current` by `direction * step`, clamped to 0–100.
pub fn step_volume(current: u8, direction: i8, step: u8) -> u8 {
    let next = i16::from(current) + i16::from(direction) * i16::from(step);
    next.clamp(0, 100) as u8
}

/// Whether a scroll step may run: at most one per [`STEP_DEBOUNCE`].
pub fn step_allowed(last: Option<Instant>, now: Instant) -> bool {
    last.is_none_or(|last| now.saturating_duration_since(last) >= STEP_DEBOUNCE)
}

/// Read the default sink and source; a missing source still yields the sink.
pub async fn get() -> Result<AudioState, Error> {
    let sink = wpctl(&["get-volume", "@DEFAULT_AUDIO_SINK@"]).await?;
    let (volume, muted) = parse_wpctl_volume(&sink).ok_or(Error::Parse)?;
    // A machine without a microphone must still show the sink volume.
    let (mic_volume, mic_muted) = match wpctl(&["get-volume", "@DEFAULT_AUDIO_SOURCE@"]).await {
        Ok(text) => parse_wpctl_volume(&text).unwrap_or((0, false)),
        Err(_) => (0, false),
    };
    Ok(AudioState {
        volume,
        muted,
        mic_volume,
        mic_muted,
    })
}

/// Set the default sink volume; values above 100 are clamped.
pub async fn set_volume(volume: u8) -> Result<(), Error> {
    let argument = format!("{}%", clamp_volume(volume));
    wpctl(&["set-volume", "@DEFAULT_AUDIO_SINK@", &argument])
        .await
        .map(|_| ())
}

/// Set the default sink mute state.
pub async fn set_muted(muted: bool) -> Result<(), Error> {
    wpctl(&["set-mute", "@DEFAULT_AUDIO_SINK@", mute_flag(muted)])
        .await
        .map(|_| ())
}

/// Set the default source mute state.
pub async fn set_mic_muted(muted: bool) -> Result<(), Error> {
    wpctl(&["set-mute", "@DEFAULT_AUDIO_SOURCE@", mute_flag(muted)])
        .await
        .map(|_| ())
}

fn mute_flag(muted: bool) -> &'static str {
    if muted { "1" } else { "0" }
}

/// Poll while the bar is visible; the key restarts the stream cleanly.
pub fn subscription() -> Subscription<Message> {
    Subscription::run(stream)
}

/// Poll state: the first pass runs immediately, then one per [`POLL`].
#[derive(Debug)]
struct Poll {
    first: bool,
    last: Option<AudioState>,
    warned: bool,
}

impl Default for Poll {
    fn default() -> Self {
        Self {
            first: true,
            last: None,
            warned: false,
        }
    }
}

fn stream() -> impl Stream<Item = Message> + use<> {
    stream::unfold(Poll::default(), |mut poll| async move {
        if !poll.first {
            tokio::time::sleep(POLL).await;
        }
        poll.first = false;
        let message = match get().await {
            Ok(state) => {
                poll.warned = false;
                poll.last = Some(state);
                Message::Audio(ServiceState::Ready(state))
            }
            Err(error) => {
                if !poll.warned {
                    tracing::warn!(%error, "cannot read the audio state");
                    poll.warned = true;
                }
                match poll.last {
                    Some(state) => Message::Audio(ServiceState::Ready(state)),
                    None => Message::Audio(ServiceState::Unavailable("wpctl is unavailable")),
                }
            }
        };
        Some((message, poll))
    })
}

/// One `wpctl` call with a timeout and a killed child on drop.
async fn wpctl(args: &[&str]) -> Result<String, Error> {
    let mut command = tokio::process::Command::new("wpctl");
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    let child = command.spawn()?;
    let output = tokio::time::timeout(TIMEOUT, child.wait_with_output())
        .await
        .map_err(|_| Error::Timeout)??;
    if !output.status.success() {
        return Err(Error::Status(output.status));
    }
    String::from_utf8(output.stdout).map_err(|_| Error::Utf8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn parses_wpctl_volume_and_mute() {
        assert_eq!(
            parse_wpctl_volume("Volume: 0.65 [MUTED]\n"),
            Some((65, true))
        );
        assert_eq!(parse_wpctl_volume("Volume: 1.00\n"), Some((100, false)));
        assert_eq!(parse_wpctl_volume("garbage"), None);
    }

    #[test]
    fn rejects_malformed_or_out_of_range_volume() {
        assert_eq!(parse_wpctl_volume("Volume: nope\n"), None);
        assert_eq!(parse_wpctl_volume("Volume: NaN\n"), None);
        assert_eq!(parse_wpctl_volume("Volume: 2.00\n"), Some((100, false)));
        assert_eq!(parse_wpctl_volume(""), None);
    }

    #[test]
    fn clamps_and_steps_volume() {
        assert_eq!(clamp_volume(0), 0);
        assert_eq!(clamp_volume(100), 100);
        assert_eq!(clamp_volume(150), 100);
        assert_eq!(step_volume(50, 0, 5), 50);
        assert_eq!(step_volume(98, 1, 5), 100);
        assert_eq!(step_volume(2, -1, 5), 0);
        assert_eq!(step_volume(0, -1, 5), 0);
    }

    #[test]
    fn debounces_rapid_steps() {
        let now = Instant::now();
        assert!(step_allowed(None, now));
        assert!(!step_allowed(Some(now), now));
        assert!(!step_allowed(Some(now), now + Duration::from_millis(39)));
        assert!(step_allowed(Some(now), now + STEP_DEBOUNCE));
    }
}
