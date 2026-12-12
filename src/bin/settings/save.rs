//! Debounced atomic config saves with one backup per session.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use cookieshell::config::Config;

/// Debounce window after the last edit.
pub const SAVE_DELAY: Duration = Duration::from_millis(400);
/// How often the app checks whether the debounce expired.
pub const SAVE_TICK: Duration = Duration::from_millis(150);

/// Debounce and backup bookkeeping.
#[derive(Debug, Clone)]
pub struct SaveState {
    pub dirty: bool,
    pub last_edit: Instant,
    /// One `<config>.bak` per process, made before the first write.
    pub backed_up: bool,
}

impl Default for SaveState {
    fn default() -> Self {
        Self {
            dirty: false,
            last_edit: Instant::now(),
            backed_up: false,
        }
    }
}

/// Whether the debounce has elapsed for a dirty config.
pub fn should_save(now: Instant, last_edit: Instant, dirty: bool) -> bool {
    dirty && now.saturating_duration_since(last_edit) >= SAVE_DELAY
}

/// Whether closing the window must save before exiting.
pub fn should_flush_on_close(state: &SaveState) -> bool {
    state.dirty
}

/// Validate, serialize, write `<config>.tmp`, rename over the config.
///
/// The first save of a session copies the existing file to `<config>.bak`
/// first; a failed save keeps `dirty` set. Returns the normalized config that
/// was written, so the caller's state matches the file.
pub fn save(config: &Config, path: &Path, state: &mut SaveState) -> Result<Config, String> {
    let normalized = config.normalized();
    let text = toml::to_string_pretty(&normalized)
        .map_err(|error| format!("cannot encode config: {error}"))?;

    if !state.backed_up && path.exists() {
        let backup = sibling(path, ".bak");
        fs::copy(path, &backup)
            .map_err(|error| format!("cannot back up {}: {error}", path.display()))?;
        state.backed_up = true;
    }

    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }

    let temporary = sibling(path, ".tmp");
    fs::write(&temporary, text)
        .map_err(|error| format!("cannot write {}: {error}", temporary.display()))?;
    fs::rename(&temporary, path).map_err(|error| {
        let _ = fs::remove_file(&temporary);
        format!("cannot replace {}: {error}", path.display())
    })?;
    state.dirty = false;
    Ok(normalized)
}

/// `<path><suffix>`, e.g. `config.toml.tmp`.
pub fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut value = path.as_os_str().to_owned();
    value.push(suffix);
    PathBuf::from(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_save_waits_for_the_debounce() {
        let start = Instant::now();
        assert!(!should_save(
            start + Duration::from_millis(399),
            start,
            true
        ));
        assert!(should_save(start + Duration::from_millis(400), start, true));
        assert!(!should_save(start + Duration::from_secs(2), start, false));
    }

    #[test]
    fn a_dirty_state_flushes_on_close() {
        let mut state = SaveState::default();
        assert!(!should_flush_on_close(&state));
        state.dirty = true;
        assert!(should_flush_on_close(&state));
    }

    #[test]
    fn save_writes_atomically_and_backs_up_once() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "[bar]\nheight = 40\n").unwrap();
        let mut state = SaveState::default();

        save(&Config::default(), &path, &mut state).unwrap();
        assert!(!state.dirty);
        assert!(path.exists());
        assert!(!sibling(&path, ".tmp").exists());
        let backup = sibling(&path, ".bak");
        assert!(backup.exists());
        assert!(
            std::fs::read_to_string(&backup)
                .unwrap()
                .contains("height = 40")
        );

        let mut edited = Config::default();
        edited.bar.height = 44;
        save(&edited, &path, &mut state).unwrap();
        assert!(
            std::fs::read_to_string(&path)
                .unwrap()
                .contains("height = 44")
        );
        assert!(
            std::fs::read_to_string(&backup)
                .unwrap()
                .contains("height = 40")
        );
        assert!(!sibling(&path, ".tmp").exists());
    }

    #[test]
    fn save_without_an_existing_config_makes_no_backup() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let mut state = SaveState::default();
        save(&Config::default(), &path, &mut state).unwrap();
        assert!(path.exists());
        assert!(!sibling(&path, ".bak").exists());
        assert!(!state.backed_up);
    }

    #[test]
    fn save_writes_normalized_values() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let mut config = Config::default();
        config.appearance.fonts.size_percent = 999;
        let mut state = SaveState::default();
        save(&config, &path, &mut state).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("size_percent = 140"));
    }
}
