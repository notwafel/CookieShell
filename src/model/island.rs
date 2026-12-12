//! Collapsed island view model and its width animation.

use crate::services::weather::Weather;
use crate::util::spring::Spring;

/// Spring-driven width shared by the collapsed island and the panel opening.
#[derive(Debug, Clone, PartialEq)]
pub struct IslandState {
    pub width: Spring,
    pub target: f32,
    /// Result of the last `update`; `new` starts settled.
    settled: bool,
}

impl IslandState {
    /// A settled island at `width`.
    pub fn new(width: f32) -> Self {
        Self {
            width: Spring::new(width),
            target: width,
            settled: true,
        }
    }

    /// Aim the spring at `target`; the next frames animate towards it.
    pub fn set_target(&mut self, target: f32) {
        self.target = target;
        self.settled = false;
    }

    /// Advance one frame; returns `true` once the spring rests at the target.
    pub fn update(&mut self, dt: f32) -> bool {
        self.settled = self.width.step(self.target, dt);
        self.settled
    }

    /// Whether the last frame settled, i.e. no more frame is needed.
    pub fn settled(&self) -> bool {
        self.settled
    }
}

/// Everything the collapsed island renders for one frame.
#[derive(Debug, Clone, PartialEq)]
pub struct IslandModel {
    pub width: f32,
    pub date: String,
    pub time: String,
    pub temp: Option<String>,
    pub volume: Option<u8>,
}

/// `"Overcast 3°"` for the island label.
pub(crate) fn weather_text(weather: &Weather) -> String {
    format!("{} {}°", weather.label, weather.temp_c.round() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn island_width_animates_toward_target() {
        let mut s = IslandState::new(320.0);
        assert!(s.settled());
        s.set_target(640.0);
        assert!(!s.settled(), "a new target needs frames");
        let mut n = 0;
        while !s.update(1.0 / 60.0) && n < 300 {
            n += 1;
        }
        assert!(n < 120);
        assert!((s.width.value - 640.0).abs() < 1.0);
        assert!(s.settled());
    }

    #[test]
    fn weather_text_formats_label_and_rounded_degrees() {
        let overcast = Weather {
            temp_c: 2.6,
            code: 3,
            label: "Overcast".to_owned(),
        };
        assert_eq!(weather_text(&overcast), "Overcast 3°");

        let freezing = Weather {
            temp_c: -0.4,
            code: 0,
            label: "Clear".to_owned(),
        };
        assert_eq!(weather_text(&freezing), "Clear 0°");
    }
}
