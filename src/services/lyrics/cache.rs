//! LRC disk cache: one file per track, written atomically.

use std::path::{Path, PathBuf};

use super::LIMIT;
use super::cache_key;

/// `~/.cache/cookieshell/lyrics/<key>.lrc`.
pub fn cache_path(title: &str, artist: &str) -> PathBuf {
    let name = format!("{}.lrc", cache_key(title, artist));
    match crate::util::cache::dir("lyrics") {
        Some(dir) => dir.join(name),
        None => PathBuf::from(name),
    }
}

pub(super) async fn read_cache(path: &Path) -> Option<String> {
    if !path.is_absolute() {
        return None;
    }
    let bytes = tokio::fs::read(path).await.ok()?;
    (bytes.len() as u64 <= LIMIT).then(|| String::from_utf8_lossy(&bytes).into_owned())
}

pub(super) async fn write_cache(path: &Path, lrc: &str) {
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
