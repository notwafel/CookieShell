//! Default sink and source volume through `wpctl`.
//!
//! Polling is one `wpctl` process per second while the bar is visible. The
//! default source is read only while the volume menu is open, and opening it
//! restarts the stream so the first source read is immediate.
//!
//! shortcut: one process fork per second (plus one for the source while the
//! volume menu is open) is cheap enough for a bar; move to a PipeWire event
//! stream if idle power shows it.

use std::io;
use std::time::{Duration, Instant};

use futures::stream::{self, Stream};
use iced::Subscription;

use crate::app::Message;
use crate::services::ServiceState;
use crate::util::spawn;

/// Time between two polls.
pub const POLL: Duration = Duration::from_secs(1);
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
    /// Whether a default source was found on the last source poll.
    pub mic_available: bool,
}

/// Why a `wpctl` call did not produce a reading.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("wpctl: {0}")]
    Io(#[from] io::Error),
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

/// Move `current` by `delta` percent, clamped to 0–100.
pub fn step_volume_amount(current: u8, delta: i16) -> u8 {
    (i16::from(current) + delta).clamp(0, 100) as u8
}

/// Move `current` by `direction * step`, clamped to 0–100.
pub fn step_volume(current: u8, direction: i8, step: u8) -> u8 {
    step_volume_amount(current, i16::from(direction) * i16::from(step))
}

/// Whether a scroll step may run: at most one per [`STEP_DEBOUNCE`].
pub fn step_allowed(last: Option<Instant>, now: Instant) -> bool {
    last.is_none_or(|last| now.saturating_duration_since(last) >= STEP_DEBOUNCE)
}

/// Read the default sink, and the source only when `include_source` is set.
///
/// A missing source still yields the sink, with `mic_available == false`.
pub async fn get(include_source: bool) -> Result<AudioState, Error> {
    let sink = wpctl(&["get-volume", "@DEFAULT_AUDIO_SINK@"]).await?;
    let (volume, muted) = parse_wpctl_volume(&sink).ok_or(Error::Parse)?;
    let (mic_volume, mic_muted, mic_available) = if include_source {
        match wpctl(&["get-volume", "@DEFAULT_AUDIO_SOURCE@"]).await {
            Ok(text) => match parse_wpctl_volume(&text) {
                Some((volume, muted)) => (volume, muted, true),
                None => (0, false, false),
            },
            Err(_) => (0, false, false),
        }
    } else {
        (0, false, false)
    };
    Ok(AudioState {
        volume,
        muted,
        mic_volume,
        mic_muted,
        mic_available,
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

/// Poll while the bar is visible.
///
/// `volume_menu_open` is the subscription key: flipping it restarts the
/// stream, so opening the volume menu reads the source immediately.
pub fn subscription(volume_menu_open: bool) -> Subscription<Message> {
    Subscription::run_with(volume_menu_open, stream)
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

fn stream(include_source: &bool) -> impl Stream<Item = Message> + use<> {
    let include_source = *include_source;
    stream::unfold(Poll::default(), move |mut poll| async move {
        if !poll.first {
            tokio::time::sleep(POLL).await;
        }
        poll.first = false;
        let message = match get(include_source).await {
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
                // A transient failure keeps the last good reading visible.
                match poll.last {
                    Some(state) => Message::Audio(ServiceState::Ready(state)),
                    None => Message::Audio(ServiceState::Unavailable("wpctl is unavailable")),
                }
            }
        };
        Some((message, poll))
    })
}

/// One `wpctl` call through the shared bounded runner.
async fn wpctl(args: &[&str]) -> Result<String, Error> {
    spawn::run_with_timeout("wpctl", args)
        .await
        .map_err(Error::from)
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
    fn sums_multiple_steps_before_clamping() {
        assert_eq!(step_volume_amount(50, 25), 75);
        assert_eq!(step_volume_amount(95, 25), 100);
        assert_eq!(step_volume_amount(5, -25), 0);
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
