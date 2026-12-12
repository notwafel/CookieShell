//! Backup of a hand-written Fastfetch config before we replace it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::MARKER;

/// Keep one copy of a hand-written config that lacks our marker.
///
/// Only a missing file is fine; any other read error is returned so a config we
/// cannot inspect is never silently replaced. Bytes are compared so non-UTF-8
/// content still gets a byte-exact backup.
pub(super) fn backup_foreign(path: &Path) -> io::Result<()> {
    let existing = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if contains(&existing, MARKER.as_bytes()) {
        return Ok(());
    }
    let backup = PathBuf::from(format!("{}.bak", path.display()));
    if !backup.exists() {
        fs::copy(path, &backup)?;
    }
    Ok(())
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty()
        && haystack
            .windows(needle.len())
            .any(|window| window == needle)
}
