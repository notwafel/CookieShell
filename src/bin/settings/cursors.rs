//! Cursor themes: scan the icon directories and apply the env file.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use cookieshell::util::env_file;
use cookieshell::util::path::home_dir;

/// One selectable cursor theme; the default entry has an empty value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CursorTheme {
    pub name: String,
    pub theme: String,
}

impl CursorTheme {
    /// The entry that keeps the compositor cursor.
    pub fn system_default() -> Self {
        Self {
            name: "System default".to_owned(),
            theme: String::new(),
        }
    }
}

/// Size range and default, in pixels.
pub const MIN_SIZE: u32 = 16;
pub const MAX_SIZE: u32 = 48;
pub const DEFAULT_SIZE: u32 = 24;

/// Round and clamp a slider value to the supported range.
pub fn clamp_size(value: f32) -> u32 {
    let rounded = if value.is_finite() {
        value.round() as i64
    } else {
        i64::from(DEFAULT_SIZE)
    };
    rounded.clamp(i64::from(MIN_SIZE), i64::from(MAX_SIZE)) as u32
}

/// Directories scanned for themes, in precedence order.
pub fn default_dirs(home: &Path) -> Vec<PathBuf> {
    let data_dirs = std::env::var("XDG_DATA_DIRS").ok();
    dirs(home, data_dirs.as_deref())
}

/// Directories for an explicit `XDG_DATA_DIRS`; `None` uses the spec default.
fn dirs(home: &Path, data_dirs: Option<&str>) -> Vec<PathBuf> {
    let mut dirs = vec![
        home.join(".icons"),
        home.join(".local/share/icons"),
        PathBuf::from("/usr/share/icons"),
    ];
    let data_dirs = data_dirs.unwrap_or("/usr/local/share:/usr/share");
    for dir in data_dirs
        .split(':')
        .map(str::trim)
        .filter(|dir| !dir.is_empty())
    {
        let path = Path::new(dir).join("icons");
        if !dirs.contains(&path) {
            dirs.push(path);
        }
    }
    dirs
}

/// Theme directories under `dirs`, deduped by name, sorted, with the default first.
///
/// A theme is a subdirectory with `cursors/left_ptr`; a symlink there counts,
/// which is how most icon packs ship.
pub fn scan(dirs: &[PathBuf]) -> Vec<CursorTheme> {
    let mut names: Vec<String> = Vec::new();
    for dir in dirs {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            if fs::symlink_metadata(path.join("cursors/left_ptr")).is_err() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if !names.iter().any(|known| known.eq_ignore_ascii_case(name)) {
                names.push(name.to_owned());
            }
        }
    }
    names.sort_by_key(|name| name.to_ascii_lowercase());

    let mut themes = Vec::with_capacity(names.len() + 1);
    themes.push(CursorTheme::system_default());
    themes.extend(names.into_iter().map(|name| CursorTheme {
        theme: name.clone(),
        name,
    }));
    themes
}

/// Scan the default directories for the current user.
pub fn scan_default() -> Vec<CursorTheme> {
    scan(&default_dirs(&home_dir()))
}

/// Write `~/.config/cookieshell/env` for `theme` and `size`.
pub fn apply(home: &Path, theme: &str, size: u32) -> io::Result<()> {
    let path = home.join(".config/cookieshell/env");
    env_file::write(&path, &env_file::content(theme, size))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn theme_dir(root: &Path, name: &str) -> PathBuf {
        let dir = root.join(name);
        fs::create_dir_all(dir.join("cursors")).unwrap();
        fs::write(dir.join("cursors/left_ptr"), b"x").unwrap();
        dir
    }

    #[test]
    fn scan_keeps_only_dirs_with_left_ptr_and_prepends_default() {
        let root = tempfile::tempdir().unwrap();
        theme_dir(root.path(), "Bibata");
        fs::create_dir_all(root.path().join("NoCursors/cursors")).unwrap();
        let themes = scan(&[root.path().to_path_buf()]);
        assert_eq!(themes[0], CursorTheme::system_default());
        assert_eq!(themes.len(), 2);
        assert_eq!(themes[1].theme, "Bibata");
    }

    #[cfg(unix)]
    #[test]
    fn scan_accepts_a_symlinked_left_ptr() {
        let root = tempfile::tempdir().unwrap();
        let real = theme_dir(root.path(), "Real");
        let dir = root.path().join("Linked/cursors");
        fs::create_dir_all(&dir).unwrap();
        std::os::unix::fs::symlink(real.join("cursors/left_ptr"), dir.join("left_ptr")).unwrap();
        let themes = scan(&[root.path().to_path_buf()]);
        assert!(themes.iter().any(|theme| theme.theme == "Linked"));
    }

    #[test]
    fn scan_dedupes_by_name_and_sorts() {
        let a = tempfile::tempdir().unwrap();
        let b = tempfile::tempdir().unwrap();
        theme_dir(a.path(), "Zeta");
        theme_dir(a.path(), "alpha");
        theme_dir(b.path(), "Zeta");
        let themes = scan(&[a.path().to_path_buf(), b.path().to_path_buf()]);
        let names: Vec<&str> = themes.iter().map(|theme| theme.theme.as_str()).collect();
        assert_eq!(names, ["", "alpha", "Zeta"]);
    }

    #[test]
    fn default_dirs_splits_xdg_data_dirs_and_skips_empty_entries() {
        let home = Path::new("/home/u");
        let found = dirs(home, Some(":/opt/share:/usr/share:"));
        assert_eq!(
            found,
            [
                home.join(".icons"),
                home.join(".local/share/icons"),
                PathBuf::from("/usr/share/icons"),
                PathBuf::from("/opt/share/icons"),
            ]
        );
    }

    #[test]
    fn default_dirs_falls_back_when_xdg_data_dirs_is_unset() {
        let found = dirs(Path::new("/home/u"), None);
        assert!(found.contains(&PathBuf::from("/usr/local/share/icons")));
        assert!(found.contains(&PathBuf::from("/usr/share/icons")));
    }

    #[test]
    fn size_clamps_to_the_supported_range() {
        assert_eq!(clamp_size(8.0), 16);
        assert_eq!(clamp_size(99.0), 48);
        assert_eq!(clamp_size(24.4), 24);
        assert_eq!(clamp_size(f32::NAN), 24);
    }

    #[test]
    fn apply_writes_the_env_atomically() {
        let home = tempfile::tempdir().unwrap();
        apply(home.path(), "Bibata", 32).unwrap();
        let path = home.path().join(".config/cookieshell/env");
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("export XCURSOR_THEME=\"Bibata\""));
        assert!(text.contains("export XCURSOR_SIZE=32"));
        assert!(!home.path().join(".config/cookieshell/env.tmp").exists());
    }
}
