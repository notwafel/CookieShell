//! `[modules.*]` sections: weather, music, tray, audio, power.

use serde::{Deserialize, Serialize};

/// Optional modules and their settings.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct Modules {
    pub weather: Weather,
    pub music: Music,
    pub tray: Tray,
    pub audio: Audio,
    pub power: Power,
}

/// Weather source and coordinates.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Weather {
    pub provider: String,
    pub latitude: f64,
    pub longitude: f64,
    pub units: String,
}

impl Default for Weather {
    fn default() -> Self {
        Self {
            provider: "open-meteo".to_owned(),
            latitude: 51.2465,
            longitude: 22.5684,
            units: "metric".to_owned(),
        }
    }
}

/// Music player and lyrics settings.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Music {
    pub lyrics: bool,
    pub lyrics_provider: String,
    pub lyrics_offset_ms: i64,
}

impl Default for Music {
    fn default() -> Self {
        Self {
            lyrics: true,
            lyrics_provider: "lrclib".to_owned(),
            lyrics_offset_ms: 0,
        }
    }
}

/// Status notifier host mode and icon limit.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Tray {
    pub mode: String,
    pub max_items: usize,
}

impl Default for Tray {
    fn default() -> Self {
        Self {
            mode: "auto".to_owned(),
            max_items: 8,
        }
    }
}

/// Volume scroll step in percent.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Audio {
    pub step: u8,
}

impl Default for Audio {
    fn default() -> Self {
        Self { step: 5 }
    }
}

/// Destructive actions that require a second click.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Power {
    pub confirm: Vec<String>,
}

impl Default for Power {
    fn default() -> Self {
        Self {
            confirm: vec!["reboot".to_owned(), "shutdown".to_owned()],
        }
    }
}
