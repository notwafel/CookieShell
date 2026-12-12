//! `[terminal]` section: the login shell and the Fastfetch preset.

use serde::{Deserialize, Serialize};

/// Terminal integration.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Terminal {
    pub shell: String,
    pub fastfetch: Fastfetch,
}

/// Shell the generated init targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Shell {
    #[default]
    Fish,
    Zsh,
    Bash,
}

impl Shell {
    /// Parse a configured name; unknown or empty names fall back to fish.
    pub fn from_name(name: &str) -> Self {
        match name.trim().to_ascii_lowercase().as_str() {
            "zsh" => Self::Zsh,
            "bash" => Self::Bash,
            _ => Self::Fish,
        }
    }

    /// Canonical lowercase name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Fish => "fish",
            Self::Zsh => "zsh",
            Self::Bash => "bash",
        }
    }
}

impl Terminal {
    /// The configured shell, with unknown names falling back to fish.
    pub fn shell(&self) -> Shell {
        Shell::from_name(&self.shell)
    }
}

impl Default for Terminal {
    fn default() -> Self {
        Self {
            shell: "fish".to_owned(),
            fastfetch: Fastfetch::default(),
        }
    }
}

/// Fastfetch preset generated on demand.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Fastfetch {
    pub enabled: bool,
    /// `distro`, `cookie` or `none`.
    pub logo: String,
    /// `everything`, `main` or `little`.
    pub info: String,
    /// `words` or `icons`.
    pub labels: String,
    pub theme_colors: bool,
}

impl Default for Fastfetch {
    fn default() -> Self {
        Self {
            enabled: true,
            logo: "cookie".to_owned(),
            info: "main".to_owned(),
            labels: "icons".to_owned(),
            theme_colors: true,
        }
    }
}
