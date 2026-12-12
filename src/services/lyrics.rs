//! LRCLIB lookup, LRC disk cache and the out-of-band fetch stream.

use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

use futures::stream::{self, Stream};
use iced::Subscription;
use serde::Deserialize;

use crate::app::Message;
use crate::util::lrc::{LrcLine, parse_lrc};

/// A fetch slower than this is treated as a failure.
pub const TIMEOUT: Duration = Duration::from_secs(10);
/// Largest LRC body accepted, in bytes.
pub const LIMIT: u64 = 2 * 1024 * 1024;
/// Search results may differ from the player's length by this much.
pub const DURATION_TOLERANCE: f64 = 2.0;

const API: &str = "https://lrclib.net/api";

/// Why a track has no synced lyrics to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("LRCLIB has no synced lyrics for this track")]
    NotFound,
    #[error("LRCLIB request failed")]
    Http,
    #[error("LRCLIB returned unusable lyrics")]
    Parse,
}

/// The LRCLIB fields the fetch reads.
#[derive(Debug, Clone, Deserialize)]
pub struct Track {
    #[serde(rename = "syncedLyrics", default)]
    pub synced_lyrics: Option<String>,
    #[serde(default)]
    pub duration: f64,
}

/// One track to fetch lyrics for; also the stream identity.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Request {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub length_ms: u64,
}

impl Request {
    /// Lyrics request for the player's current track.
    pub fn for_player(player: &crate::services::mpris::PlayerState) -> Self {
        Self {
            title: player.title.clone(),
            artist: player.artist.clone(),
            album: player.album.clone(),
            length_ms: player.length_ms.unwrap_or(0),
        }
    }

    /// Cache key of the track these lyrics belong to.
    pub fn key(&self) -> String {
        cache_key(&self.title, &self.artist)
    }
}

/// Trim and lowercase before hashing or comparing.
pub fn normalize(value: &str) -> String {
    value.trim().to_lowercase()
}

/// Hex SHA-256 of `title|artist`, both normalized.
pub fn cache_key(title: &str, artist: &str) -> String {
    use sha2::Digest as _;
    let digest = sha2::Sha256::digest(format!("{}|{}", normalize(title), normalize(artist)));
    let mut key = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(key, "{byte:02x}");
    }
    key
}

/// `~/.cache/cookieshell/lyrics/<key>.lrc`.
pub fn cache_path(title: &str, artist: &str) -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    home.join(".cache/cookieshell/lyrics")
        .join(format!("{}.lrc", cache_key(title, artist)))
}

/// Whether a search result's duration is within the tolerance of the track.
pub fn within_tolerance(duration_secs: f64, length_ms: u64) -> bool {
    let target = length_ms as f64 / 1000.0;
    (duration_secs - target).abs() <= DURATION_TOLERANCE
}

/// Whether a search result actually carries synced lyrics to show.
fn has_synced(track: &Track) -> bool {
    track
        .synced_lyrics
        .as_deref()
        .is_some_and(|lrc| !lrc.trim().is_empty())
}

/// First search result with synced lyrics matching the track length.
pub fn first_duration_match(tracks: &[Track], length_ms: u64) -> Option<usize> {
    tracks
        .iter()
        .position(|track| has_synced(track) && within_tolerance(track.duration, length_ms))
}

/// First search result with synced lyrics, for a track of unknown length.
pub fn first_synced(tracks: &[Track]) -> Option<usize> {
    tracks.iter().position(has_synced)
}

/// Fetch lyrics for one track; a cache hit skips HTTP entirely.
pub async fn fetch(
    title: &str,
    artist: &str,
    album: &str,
    length_ms: u64,
) -> Result<Vec<LrcLine>, Error> {
    let path = cache_path(title, artist);
    if let Some(lrc) = read_cache(&path).await {
        let lines = parse_lrc(&lrc);
        if !lines.is_empty() {
            return Ok(lines);
        }
    }

    let client = client().ok_or(Error::Http)?;
    let lrc = get_synced(client, title, artist, album, length_ms).await?;
    let lines = parse_lrc(&lrc);
    if lines.is_empty() {
        return Err(Error::Parse);
    }
    write_cache(&path, &lrc).await;
    Ok(lines)
}

/// Fetch once per request identity while lyrics are visible.
pub fn subscription(request: Option<Request>) -> Subscription<Message> {
    match request {
        Some(request) => Subscription::run_with(request, stream),
        None => Subscription::none(),
    }
}

fn stream(request: &Request) -> impl Stream<Item = Message> + use<> {
    let request = request.clone();
    let key = request.key();
    stream::once(async move {
        let result = fetch(
            &request.title,
            &request.artist,
            &request.album,
            request.length_ms,
        )
        .await;
        if let Err(error) = &result {
            tracing::warn!(%error, track = %request.title, "no synced lyrics");
        }
        Message::Lyrics { key, result }
    })
}

/// `/api/get`, then `/api/search` when the direct lookup has nothing.
async fn get_synced(
    client: &reqwest::Client,
    title: &str,
    artist: &str,
    album: &str,
    length_ms: u64,
) -> Result<String, Error> {
    // Without a known length the direct lookup cannot match, so search instead.
    if length_ms > 0 {
        let seconds = (length_ms / 1000).to_string();
        let direct = client
            .get(format!("{API}/get"))
            .query(&[
                ("track_name", title),
                ("artist_name", artist),
                ("album_name", album),
                ("duration", seconds.as_str()),
            ])
            .send()
            .await
            .map_err(|error| {
                tracing::warn!(%error, "LRCLIB lookup failed");
                Error::Http
            })?;

        if direct.status().is_success() {
            let body = read_body(direct).await?;
            let track: Track = serde_json::from_str(&body).map_err(|_| Error::Parse)?;
            if let Some(lrc) = track.synced_lyrics.filter(|lrc| !lrc.trim().is_empty()) {
                return Ok(lrc);
            }
        } else if direct.status() != reqwest::StatusCode::NOT_FOUND {
            return Err(Error::Http);
        }
    }

    let search = client
        .get(format!("{API}/search"))
        .query(&[("track_name", title), ("artist_name", artist)])
        .send()
        .await
        .map_err(|error| {
            tracing::warn!(%error, "LRCLIB search failed");
            Error::Http
        })?;
    if !search.status().is_success() {
        return Err(Error::Http);
    }
    let body = read_body(search).await?;
    let tracks: Vec<Track> = serde_json::from_str(&body).map_err(|_| Error::Parse)?;
    let index = if length_ms > 0 {
        first_duration_match(&tracks, length_ms)
    } else {
        first_synced(&tracks)
    }
    .ok_or(Error::NotFound)?;
    tracks[index]
        .synced_lyrics
        .clone()
        .filter(|lrc| !lrc.trim().is_empty())
        .ok_or(Error::NotFound)
}

/// Read a body chunk by chunk, aborting once it passes [`LIMIT`].
async fn read_body(response: reqwest::Response) -> Result<String, Error> {
    if response.content_length().is_some_and(|len| len > LIMIT) {
        return Err(Error::Parse);
    }
    let mut body = Vec::new();
    let mut response = response;
    while let Some(chunk) = response.chunk().await.map_err(|_| Error::Http)? {
        if body.len() as u64 + chunk.len() as u64 > LIMIT {
            return Err(Error::Parse);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(String::from_utf8_lossy(&body).into_owned())
}

async fn read_cache(path: &std::path::Path) -> Option<String> {
    if !path.is_absolute() {
        return None;
    }
    let bytes = tokio::fs::read(path).await.ok()?;
    (bytes.len() as u64 <= LIMIT).then(|| String::from_utf8_lossy(&bytes).into_owned())
}

async fn write_cache(path: &std::path::Path, lrc: &str) {
    if !path.is_absolute() {
        return;
    }
    if let Some(parent) = path.parent() {
        let _ = tokio::fs::create_dir_all(parent).await;
    }
    // Write a sibling then rename, so a crash never leaves a truncated file
    // that would parse fine and be served forever. The temp name carries a
    // unique suffix so two fetches for one track cannot clobber each other.
    let temp = path.with_extension(format!("{}.lrc.tmp", unique_suffix()));
    if tokio::fs::write(&temp, lrc).await.is_err() {
        let _ = tokio::fs::remove_file(&temp).await;
        return;
    }
    if tokio::fs::rename(&temp, path).await.is_err() {
        let _ = tokio::fs::remove_file(&temp).await;
    }
}

/// Process id plus a counter: enough to keep concurrent writes apart.
fn unique_suffix() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    format!(
        "{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    )
}

fn client() -> Option<&'static reqwest::Client> {
    static CLIENT: OnceLock<Option<reqwest::Client>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            match reqwest::Client::builder()
                .timeout(TIMEOUT)
                .user_agent(concat!("cookieshell/", env!("CARGO_PKG_VERSION")))
                .build()
            {
                Ok(client) => Some(client),
                Err(error) => {
                    tracing::warn!(%error, "cannot build the lyrics client");
                    None
                }
            }
        })
        .as_ref()
}

#[cfg(test)]
mod tests;
