//! MPRIS player state through the session bus.
//!
//! Discovery lists `org.mpris.MediaPlayer2.*`, skips the playerctld proxy and
//! prefers a playing player. Artwork is fetched only when its URL changes and
//! cached on disk; the state carries a decoded image handle, never raw bytes.

mod art;
mod player;

use std::collections::HashMap;
use std::fmt::Write as _;
use std::time::{Duration, Instant};

use iced::widget::image::Handle;
use zbus::zvariant::OwnedValue;

pub use player::{command, subscription};

/// Time between two polls.
pub const POLL: Duration = Duration::from_secs(1);
/// A single MPRIS call slower than this counts as a dead player.
pub const CALL_TIMEOUT: Duration = Duration::from_secs(2);
/// Timeout for an artwork download.
pub const ART_TIMEOUT: Duration = Duration::from_secs(10);
/// Largest artwork accepted, in bytes.
pub const ART_LIMIT: u64 = 4 * 1024 * 1024;

const PREFIX: &str = "org.mpris.MediaPlayer2.";
const EXCLUDED: &str = "org.mpris.MediaPlayer2.playerctld";

/// Playback status reported by the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Playback {
    Playing,
    Paused,
    #[default]
    Stopped,
}

impl Playback {
    /// Map the `PlaybackStatus` property.
    pub fn from_status(status: &str) -> Self {
        match status {
            "Playing" => Self::Playing,
            "Paused" => Self::Paused,
            _ => Self::Stopped,
        }
    }

    pub fn is_playing(self) -> bool {
        self == Self::Playing
    }
}

/// Everything the Music tab and the island menu render.
#[derive(Debug, Clone)]
pub struct PlayerState {
    pub status: Playback,
    pub title: String,
    pub artist: String,
    pub album: String,
    /// Decoded `mpris:artUrl`: an http(s) URL or an absolute file path.
    pub art_url: Option<String>,
    /// Decoded artwork, built once per fetch.
    pub art: Option<Handle>,
    pub position_ms: u64,
    pub length_ms: Option<u64>,
    pub can_go_next: bool,
    pub can_go_previous: bool,
}

/// A player control sent by the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    PlayPause,
    Next,
    Previous,
    /// Relative seek in microseconds; never negative.
    Seek(i64),
}

/// Why a player read or command did not complete.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("MPRIS: {0}")]
    Bus(#[from] zbus::Error),
    #[error("MPRIS call timed out")]
    Timeout,
    #[error("no MPRIS player is running")]
    NoPlayer,
}

/// Read `Metadata` pairs into `(title, artist, album, art_url)`.
pub fn track_from_pairs(pairs: &[(String, String)]) -> (String, String, String, Option<String>) {
    let get = |key: &str| {
        pairs
            .iter()
            .find(|(pair, _)| pair == key)
            .map(|(_, value)| value.as_str())
    };
    (
        get("xesam:title").unwrap_or_default().to_owned(),
        get("xesam:artist").unwrap_or_default().to_owned(),
        get("xesam:album").unwrap_or_default().to_owned(),
        get("mpris:artUrl").and_then(art::decode_art_url),
    )
}

/// Position at `now`, interpolated from a reading taken at `base_at`.
pub fn interpolate_position(base_ms: u64, base_at: Instant, playing: bool, now: Instant) -> u64 {
    if !playing {
        return base_ms;
    }
    let elapsed = now.saturating_duration_since(base_at).as_millis();
    base_ms.saturating_add(u64::try_from(elapsed).unwrap_or(u64::MAX))
}

/// Keep a position inside a known track length.
pub fn clamp_position(position_ms: u64, length_ms: Option<u64>) -> u64 {
    match length_ms {
        Some(length) if length > 0 => position_ms.min(length),
        _ => position_ms,
    }
}

/// Relative seek for a click at `fraction` of the track, in microseconds.
pub fn seek_delta_us(fraction: f32, position_ms: u64, length_ms: u64) -> i64 {
    let fraction = if fraction.is_finite() {
        f64::from(fraction).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let delta = (fraction * length_ms as f64 - position_ms as f64) * 1000.0;
    if delta <= 0.0 {
        0
    } else {
        delta.round().min(i64::MAX as f64) as i64
    }
}

/// Hex cache key for an artwork URL.
pub fn art_cache_key(url: &str) -> String {
    let digest = <sha2::Sha256 as sha2::Digest>::digest(url.as_bytes());
    let mut key = String::with_capacity(64);
    for byte in digest {
        let _ = write!(key, "{byte:02x}");
    }
    key
}

/// Decode a `Metadata` map into string pairs.
pub fn metadata_pairs(metadata: &HashMap<String, OwnedValue>) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for key in ["xesam:title", "xesam:album", "mpris:artUrl"] {
        if let Some(value) = string_value(metadata, key) {
            pairs.push((key.to_owned(), value));
        }
    }
    if let Some(artist) = artist_value(metadata) {
        pairs.push(("xesam:artist".to_owned(), artist));
    }
    if let Some(micros) = metadata
        .get("mpris:length")
        .and_then(|value| i64::try_from(value.clone()).ok())
    {
        pairs.push(("mpris:length".to_owned(), micros.to_string()));
    }
    pairs
}

/// Track length in milliseconds from `mpris:length` microseconds.
pub fn length_from_pairs(pairs: &[(String, String)]) -> Option<u64> {
    let micros = pairs
        .iter()
        .find(|(key, _)| key == "mpris:length")?
        .1
        .parse::<i64>()
        .ok()?;
    (micros >= 0).then_some((micros as u64) / 1000)
}

/// MPRIS bus names, filtered and ordered as the bus returned them.
pub fn player_names(names: &[String]) -> Vec<&String> {
    names.iter().filter(|name| is_player(name)).collect()
}

/// Preferred player order: playing players first, then the rest in bus order.
pub fn preference_order(statuses: &[Playback]) -> Vec<usize> {
    (0..statuses.len())
        .filter(|&index| statuses[index].is_playing())
        .chain((0..statuses.len()).filter(|&index| !statuses[index].is_playing()))
        .collect()
}

fn is_player(name: &str) -> bool {
    name.starts_with(PREFIX) && name != EXCLUDED
}

fn string_value(metadata: &HashMap<String, OwnedValue>, key: &str) -> Option<String> {
    String::try_from(metadata.get(key)?.clone()).ok()
}

fn artist_value(metadata: &HashMap<String, OwnedValue>) -> Option<String> {
    let value = metadata.get("xesam:artist")?.clone();
    if let Ok(artists) = Vec::<String>::try_from(value.clone()) {
        return Some(artists.join(", "));
    }
    String::try_from(value).ok()
}

#[cfg(test)]
mod tests;
