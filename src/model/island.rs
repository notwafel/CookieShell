//! Collapsed island view model and its width animation.

use crate::app::App;
use crate::services::weather::Weather;
use crate::util::spring::Spring;

/// Spring-driven width shared by the collapsed island and the panel opening.
#[derive(Debug, Clone, PartialEq)]
pub struct IslandState {
    pub width: Spring,
    pub target: f32,
}

impl IslandState {
    /// A settled island at `width`.
    pub fn new(width: f32) -> Self {
        Self {
            width: Spring::new(width),
            target: width,
        }
    }

    /// Aim the spring at `target`; the next frames animate towards it.
    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    /// Advance one frame; returns `true` once the spring rests at the target.
    pub fn update(&mut self, dt: f32) -> bool {
        self.width.step(self.target, dt)
    }

    /// Whether the width is already at its target, i.e. no frame is needed.
    pub fn settled(&self) -> bool {
        (self.width.value - self.target).abs() < f32::EPSILON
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

impl IslandModel {
    /// Read the island from app state; hidden modules become `None`, so the
    /// row keeps its height instead of collapsing to an empty part.
    pub fn from_app(app: &App) -> Self {
        Self {
            width: app.island.width.value,
            date: app.clock_date.clone(),
            time: app.clock_time.clone(),
            temp: if app.cfg.island.show_weather {
                app.weather.as_ref().map(weather_text)
            } else {
                None
            },
            volume: if app.cfg.island.show_volume {
                app.volume
            } else {
                None
            },
        }
    }
}

fn weather_text(weather: &Weather) -> String {
    format!("{} {}°", weather.label, weather.temp_c.round() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Message;
    use crate::config::Config;

    #[test]
    fn island_width_animates_toward_target() {
        let mut s = IslandState::new(320.0);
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
    fn island_model_reads_clock_weather_and_volume() {
        let mut app = App::new(Config::default());
        app.clock_date = "Fri · 11/12".to_owned();
        app.clock_time = "18:59".to_owned();
        app.weather = Some(Weather {
            temp_c: 2.6,
            code: 3,
            label: "Overcast".to_owned(),
        });
        app.volume = Some(45);

        let model = IslandModel::from_app(&app);
        assert_eq!(model.width, 320.0);
        assert_eq!(model.date, "Fri · 11/12");
        assert_eq!(model.time, "18:59");
        assert_eq!(model.temp.as_deref(), Some("Overcast 3°"));
        assert_eq!(model.volume, Some(45));
    }

    #[test]
    fn island_model_hides_disabled_parts() {
        let mut app = App::new(Config::default());
        app.cfg.island.show_weather = false;
        app.cfg.island.show_volume = false;
        app.weather = Some(Weather {
            temp_c: 2.6,
            code: 3,
            label: "Overcast".to_owned(),
        });
        app.volume = Some(45);

        let model = IslandModel::from_app(&app);
        assert_eq!(model.temp, None);
        assert_eq!(model.volume, None);
    }

    #[test]
    fn toggling_the_panel_animates_the_width() {
        let mut app = App::new(Config::default());
        let _ = app.update(Message::IslandToggle);
        assert_eq!(app.island.target, 640.0);
        let _ = app.update(Message::IslandToggle);
        assert_eq!(app.island.target, 320.0);
    }
}
