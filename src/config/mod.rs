//! TOML configuration: schema, defaults, loading and reload classification.

pub mod appearance;
pub mod bar;
pub mod desktops;
pub mod island;
pub mod modules;
pub mod terminal;
pub mod watch;

pub use appearance::{Appearance, Colors, Components, Cursors, Fonts, Shapes, Windows};
pub use bar::Bar;
pub use desktops::{DesktopItem, Desktops};
pub use island::Island;
pub use modules::{Audio, Modules, Music, Power, Tray, Weather};
pub use terminal::{Fastfetch, Shell, Terminal};

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Root configuration; every section is optional in the file.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct Config {
    pub bar: Bar,
    pub island: Island,
    pub desktops: Desktops,
    pub modules: Modules,
    pub appearance: Appearance,
    pub terminal: Terminal,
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

impl Config {
    /// Keep every geometry field from `old`; apply everything else.
    pub fn with_geometry_from(mut self, old: &Config) -> Self {
        self.bar.height = old.bar.height;
        self.bar.margin = old.bar.margin;
        self.bar.output = old.bar.output.clone();
        self.bar.font = old.bar.font.clone();
        self.bar.font_size = old.bar.font_size;
        self.island.width_collapsed = old.island.width_collapsed;
        self.island.width_expanded = old.island.width_expanded;
        self
    }

    /// Clamp every out-of-range value; serialization writes this form.
    pub fn normalized(&self) -> Self {
        let mut config = self.clone();
        let appearance = &mut config.appearance;
        appearance.fonts.size_percent = appearance.fonts.size_percent.clamp(80, 140);
        appearance.shapes.corners = clamp_f32(appearance.shapes.corners, 0.5, 2.0, 1.0);
        appearance.components.slider_thickness =
            clamp_f32(appearance.components.slider_thickness, 0.5, 2.0, 0.9);
        appearance.components.progress_thickness =
            appearance.components.progress_thickness.clamp(1, 12);
        appearance.cursors.size = appearance.cursors.size.clamp(16, 48);
        appearance.windows.shadow_intensity = appearance.windows.shadow_intensity.clamp(0, 100);
        appearance.windows.shell_intensity = appearance.windows.shell_intensity.clamp(0, 100);
        appearance.windows.shadow_thickness = appearance.windows.shadow_thickness.min(64);
        appearance.windows.shell_thickness = appearance.windows.shell_thickness.min(64);
        config
    }
}

/// Clamp a finite value into `min..=max`; a non-finite value becomes `fallback`.
fn clamp_f32(value: f32, min: f32, max: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        fallback
    }
}

/// Every geometry field that differs between `old` and `new`, for the reload
/// warning.
pub fn geometry_changes(old: &Config, new: &Config) -> Vec<&'static str> {
    let mut fields = Vec::new();
    if old.bar.height != new.bar.height {
        fields.push("bar.height");
    }
    if old.bar.margin != new.bar.margin {
        fields.push("bar.margin");
    }
    if old.bar.output != new.bar.output {
        fields.push("bar.output");
    }
    if old.bar.font != new.bar.font {
        fields.push("bar.font");
    }
    if old.bar.font_size != new.bar.font_size {
        fields.push("bar.font_size");
    }
    if old.island.width_collapsed != new.island.width_collapsed {
        fields.push("island.width_collapsed");
    }
    if old.island.width_expanded != new.island.width_expanded {
        fields.push("island.width_expanded");
    }
    fields
}

#[cfg(test)]
mod tests;
#[cfg(test)]
#[path = "tests_appearance.rs"]
mod tests_appearance;
