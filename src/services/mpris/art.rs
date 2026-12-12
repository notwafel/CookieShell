//! Artwork decode, download and disk cache.

use std::path::PathBuf;
use std::sync::OnceLock;

use iced::widget::image::Handle;

use super::{ART_LIMIT, ART_TIMEOUT, art_cache_key};

/// A `file://` URL becomes a local path; http(s) stays a URL.
pub(super) fn decode_art_url(url: &str) -> Option<String> {
    if let Some(path) = url.strip_prefix("file://") {
        let path = path.strip_prefix("localhost").unwrap_or(path);
        return Some(percent_decode(path));
    }
    (url.starts_with("http://") || url.starts_with("https://")).then(|| url.to_owned())
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let (Some(high), Some(low)) = (hex(bytes[index + 1]), hex(bytes[index + 2])) {
                out.push(high * 16 + low);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

pub(super) async fn load_art(url: &str) -> Option<Handle> {
    let bytes = if url.starts_with("http://") || url.starts_with("https://") {
        let path = art_cache_path(url)?;
        match tokio::fs::read(&path).await {
            Ok(bytes) => bytes,
            Err(_) => {
                let bytes = fetch_art(url).await?;
                if let Some(parent) = path.parent() {
                    let _ = tokio::fs::create_dir_all(parent).await;
                }
                let _ = tokio::fs::write(&path, &bytes).await;
                bytes
            }
        }
    } else {
        tokio::fs::read(url).await.ok()?
    };
    if bytes.is_empty() || bytes.len() as u64 > ART_LIMIT {
        return None;
    }
    Some(Handle::from_bytes(bytes))
}

async fn fetch_art(url: &str) -> Option<Vec<u8>> {
    let client = art_client()?;
    let response = client.get(url).send().await.ok()?.error_for_status().ok()?;
    if response.content_length().is_some_and(|len| len > ART_LIMIT) {
        return None;
    }
    // shortcut: the body is buffered before the size cap is checked; stream it
    // if a player ever serves oversized artwork.
    let bytes = response.bytes().await.ok()?;
    (bytes.len() as u64 <= ART_LIMIT).then(|| bytes.to_vec())
}

fn art_client() -> Option<&'static reqwest::Client> {
    static CLIENT: OnceLock<Option<reqwest::Client>> = OnceLock::new();
    CLIENT
        .get_or_init(
            || match reqwest::Client::builder().timeout(ART_TIMEOUT).build() {
                Ok(client) => Some(client),
                Err(error) => {
                    tracing::warn!(%error, "cannot build the artwork client");
                    None
                }
            },
        )
        .as_ref()
}

fn art_cache_path(url: &str) -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join(".cache/cookieshell/art")
            .join(art_cache_key(url)),
    )
}
