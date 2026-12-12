//! Debounced atomic config saves with a first-write backup.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use cookieshell::config::Config;
use cookieshell::util::env_file;

/// Debounce window after the last edit.
pub const SAVE_DELAY: Duration = Duration::from_millis(400);
/// How often the app checks whether the debounce expired.
pub const SAVE_TICK: Duration = Duration::from_millis(150);

/// Debounce and backup bookkeeping.
#[derive(Debug, Clone)]
pub struct SaveState {
    pub dirty: bool,
    pub last_edit: Instant,
    /// At most one backup attempt per process; an existing `.bak` is kept.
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

/// Validate, serialize and write the config through the shared atomic writer.
///
/// The writer resolves a symlinked config and replaces its target, preserves
/// the existing mode and errors on a dangling link instead of replacing it.
/// The first save of a session creates `<config>.bak` only when no backup
/// exists yet, so the hand-written original is never overwritten; a failed
/// save keeps `dirty` set. Returns the normalized config that was written, so
/// the caller's state matches the file.
pub fn save(config: &Config, path: &Path, state: &mut SaveState) -> Result<Config, String> {
    let normalized = config.normalized();
    let text = toml::to_string_pretty(&normalized)
        .map_err(|error| format!("cannot encode config: {error}"))?;

    if !state.backed_up && path.exists() {
        let backup = sibling(path, ".bak");
        if !backup.exists() {
            fs::copy(path, &backup)
                .map_err(|error| format!("cannot back up {}: {error}", path.display()))?;
        }
        state.backed_up = true;
    }

    env_file::write(path, &text)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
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

    #[test]
    fn an_existing_backup_is_never_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "[bar]\nheight = 40\n").unwrap();
        let backup = sibling(&path, ".bak");
        std::fs::write(&backup, "hand-written original\n").unwrap();

        let mut state = SaveState::default();
        save(&Config::default(), &path, &mut state).unwrap();
        assert_eq!(
            std::fs::read_to_string(&backup).unwrap(),
            "hand-written original\n"
        );
        assert!(state.backed_up);
    }

    #[cfg(unix)]
    #[test]
    fn save_keeps_a_symlink_and_updates_its_target() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("dotfiles/config.toml");
        std::fs::create_dir_all(real.parent().unwrap()).unwrap();
        std::fs::write(&real, "[bar]\nheight = 40\n").unwrap();
        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o600)).unwrap();
        let link = dir.path().join("config.toml");
        std::os::unix::fs::symlink(&real, &link).unwrap();

        let mut state = SaveState::default();
        save(&Config::default(), &link, &mut state).unwrap();
        assert!(
            std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(
            std::fs::read_to_string(&real)
                .unwrap()
                .contains("height = 36")
        );
        let mode = std::fs::metadata(&real).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    #[cfg(unix)]
    #[test]
    fn a_dangling_symlink_is_an_error_not_a_replacement() {
        let dir = tempfile::tempdir().unwrap();
        let link = dir.path().join("config.toml");
        std::os::unix::fs::symlink(dir.path().join("missing.toml"), &link).unwrap();

        let mut state = SaveState::default();
        assert!(save(&Config::default(), &link, &mut state).is_err());
        assert!(
            std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
    }
}
