//! TOML configuration: schema, defaults, loading and reload classification.

pub mod bar;
pub mod desktops;
pub mod island;
pub mod modules;

pub use bar::Bar;
pub use desktops::{DesktopItem, Desktops};
pub use island::Island;
pub use modules::{Audio, Modules, Music, Power, Tray, Weather};

use std::path::{Path, PathBuf};

use serde::Deserialize;

/// Root configuration; every section is optional in the file.
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
#[serde(default)]
pub struct Config {
    pub bar: Bar,
    pub island: Island,
    pub desktops: Desktops,
    pub modules: Modules,
}

/// Why a config could not be loaded.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("cannot read {}: {source}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot parse {}: {message}", path.display())]
    Parse { path: PathBuf, message: String },
}

/// What a config change requires.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReloadKind {
    /// Applies without touching surfaces.
    Live,
    /// Surface geometry must be recreated; the field name is reported.
    NeedsRestart(&'static str),
}

/// Default config path: `$XDG_CONFIG_HOME/cookieshell/config.toml`, else
/// `$HOME/.config/cookieshell/config.toml`.
pub fn path() -> PathBuf {
    path_from(
        std::env::var_os("XDG_CONFIG_HOME").as_deref(),
        std::env::var_os("HOME").as_deref(),
    )
}

/// Resolve the config path from raw environment values.
///
/// With neither `XDG_CONFIG_HOME` nor `HOME`, the base is `.`, i.e.
/// `./cookieshell/config.toml`: deliberate and visible rather than a silent
/// read from some other directory.
fn path_from(xdg: Option<&std::ffi::OsStr>, home: Option<&std::ffi::OsStr>) -> PathBuf {
    let base = xdg
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| home.map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("cookieshell").join("config.toml")
}

/// Load and parse `path`, returning unknown-key warnings.
pub fn load(path: &Path) -> Result<(Config, Vec<String>), ConfigError> {
    let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let deserializer =
        toml::de::Deserializer::parse(&text).map_err(|error| ConfigError::Parse {
            path: path.to_path_buf(),
            message: error.to_string(),
        })?;
    let mut warnings = Vec::new();
    let mut config: Config = serde_ignored::deserialize(deserializer, |key| {
        warnings.push(format!("unknown key: {key}"));
    })
    .map_err(|error| ConfigError::Parse {
        path: path.to_path_buf(),
        message: error.to_string(),
    })?;
    config.island.tabs.retain(|name| {
        let known = crate::tabs::Tab::from_name(name).is_some();
        if !known {
            warnings.push(format!("unknown island tab: {name}"));
        }
        known
    });
    Ok((config, warnings))
}

/// Load `path`, falling back to defaults when it is missing or invalid.
///
/// A missing file is silent; a broken file yields one warning.
pub fn load_or_default(path: &Path) -> (Config, Vec<String>) {
    if !path.exists() {
        return (Config::default(), Vec::new());
    }
    match load(path) {
        Ok(loaded) => loaded,
        Err(error) => {
            tracing::warn!("{error}");
            (Config::default(), vec![error.to_string()])
        }
    }
}

/// Classify a config change. Restart-required fields are checked first, in
/// surface-geometry order; everything else reloads live.
pub fn reload_kind(old: &Config, new: &Config) -> ReloadKind {
    if old.bar.height != new.bar.height {
        return ReloadKind::NeedsRestart("bar.height");
    }
    if old.bar.margin != new.bar.margin {
        return ReloadKind::NeedsRestart("bar.margin");
    }
    if old.bar.output != new.bar.output {
        return ReloadKind::NeedsRestart("bar.output");
    }
    if old.bar.font != new.bar.font {
        return ReloadKind::NeedsRestart("bar.font");
    }
    if old.bar.font_size != new.bar.font_size {
        return ReloadKind::NeedsRestart("bar.font_size");
    }
    if old.island.width_collapsed != new.island.width_collapsed {
        return ReloadKind::NeedsRestart("island.width_collapsed");
    }
    if old.island.width_expanded != new.island.width_expanded {
        return ReloadKind::NeedsRestart("island.width_expanded");
    }
    ReloadKind::Live
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn missing_file_yields_defaults() {
        let (cfg, warnings) = load_or_default(Path::new("/nonexistent/cookieshell.toml"));
        assert_eq!(cfg.bar.height, 36);
        assert!(warnings.is_empty());
    }

    #[test]
    fn partial_toml_keeps_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("config.toml");
        std::fs::write(&p, "[bar]\nheight = 44\n").unwrap();
        let (cfg, _) = load(&p).unwrap();
        assert_eq!(cfg.bar.height, 44);
        assert_eq!(cfg.bar.margin, 8);
    }

    #[test]
    fn unknown_key_is_warning_not_error() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("config.toml");
        std::fs::write(&p, "[bar]\nheight = 40\nnonsense = 1\n").unwrap();
        let (cfg, warnings) = load(&p).unwrap();
        assert_eq!(cfg.bar.height, 40);
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("nonsense"));
    }

    #[test]
    fn unknown_island_tabs_warn_and_are_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("config.toml");
        std::fs::write(&p, "[island]\ntabs = [\"today\", \"wat\", \"Music\"]\n").unwrap();
        let (cfg, warnings) = load(&p).unwrap();
        assert_eq!(
            cfg.island.tabs,
            vec!["today".to_owned(), "Music".to_owned()]
        );
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("wat"));
    }

    #[test]
    fn malformed_toml_is_parse_error() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("config.toml");
        std::fs::write(&p, "[bar\n").unwrap();
        assert!(matches!(load(&p), Err(ConfigError::Parse { .. })));
    }

    #[test]
    fn type_mismatch_is_parse_error() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("config.toml");
        std::fs::write(&p, "[bar]\nheight = \"tall\"\n").unwrap();
        assert!(matches!(load(&p), Err(ConfigError::Parse { .. })));
    }

    #[test]
    fn path_prefers_xdg_config_home() {
        let path = path_from(
            Some(std::ffi::OsStr::new("/xdg")),
            Some(std::ffi::OsStr::new("/home/u")),
        );
        assert_eq!(path, PathBuf::from("/xdg/cookieshell/config.toml"));
    }

    #[test]
    fn path_falls_back_to_home_config() {
        let path = path_from(None, Some(std::ffi::OsStr::new("/home/u")));
        assert_eq!(
            path,
            PathBuf::from("/home/u/.config/cookieshell/config.toml")
        );
    }

    #[test]
    fn path_ignores_empty_xdg() {
        let path = path_from(
            Some(std::ffi::OsStr::new("")),
            Some(std::ffi::OsStr::new("/home/u")),
        );
        assert_eq!(
            path,
            PathBuf::from("/home/u/.config/cookieshell/config.toml")
        );
    }

    #[test]
    fn path_without_env_is_relative() {
        let path = path_from(None, None);
        assert_eq!(path, PathBuf::from("./cookieshell/config.toml"));
    }

    #[test]
    fn reload_kind_flags_geometry() {
        let a = Config::default();
        let mut b = a.clone();
        assert_eq!(reload_kind(&a, &b), ReloadKind::Live);
        b.bar.height = 50;
        assert_eq!(reload_kind(&a, &b), ReloadKind::NeedsRestart("bar.height"));
        b = a.clone();
        b.bar.foreground = "#ffffff".into();
        assert_eq!(reload_kind(&a, &b), ReloadKind::Live);
    }

    #[test]
    fn reload_kind_flags_margin() {
        let a = Config::default();
        let mut b = a.clone();
        b.bar.margin = 12;
        assert_eq!(reload_kind(&a, &b), ReloadKind::NeedsRestart("bar.margin"));
    }

    #[test]
    fn reload_kind_reports_first_restart_field() {
        let a = Config::default();
        let mut b = a.clone();
        b.bar.font = "JetBrains Mono".into();
        b.bar.font_size = 15.0;
        assert_eq!(reload_kind(&a, &b), ReloadKind::NeedsRestart("bar.font"));
        b = a.clone();
        b.island.width_collapsed = 300;
        b.island.width_expanded = 600;
        assert_eq!(
            reload_kind(&a, &b),
            ReloadKind::NeedsRestart("island.width_collapsed")
        );
    }

    #[test]
    fn reload_kind_flags_output_and_expanded_width() {
        let a = Config::default();
        let mut b = a.clone();
        b.bar.output = "DP-1".into();
        assert_eq!(reload_kind(&a, &b), ReloadKind::NeedsRestart("bar.output"));
        b = a.clone();
        b.island.width_expanded = 700;
        assert_eq!(
            reload_kind(&a, &b),
            ReloadKind::NeedsRestart("island.width_expanded")
        );
    }

    #[test]
    fn nested_sections_parse_without_warnings() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("config.toml");
        std::fs::write(
            &p,
            "[island]\nwidth_expanded = 700\n\n\
             [[desktops.items]]\nname = \"main\"\nlabel = \"1\"\nx = 100.0\ny = -50.0\n\n\
             [modules.weather]\nlatitude = 52.0\n\n[modules.tray]\nmode = \"off\"\n",
        )
        .unwrap();
        let (cfg, warnings) = load(&p).unwrap();
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(cfg.island.width_expanded, 700);
        assert_eq!(cfg.desktops.items.len(), 1);
        assert_eq!(cfg.desktops.items[0].x, 100.0);
        assert_eq!(cfg.desktops.items[0].zoom, 1.0);
        assert_eq!(cfg.modules.weather.latitude, 52.0);
        assert_eq!(cfg.modules.weather.units, "metric");
        assert_eq!(cfg.modules.tray.mode, "off");
        assert_eq!(cfg.modules.tray.max_items, 8);
    }
}
