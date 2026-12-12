//! Shape selection and the corner multiplier.

use iced::Task;

use cookieshell::config::Shapes as ConfigShapes;
use cookieshell::theme::shape;

use super::Settings;
use crate::message::Message;

impl Settings {
    /// Choose a shape by name; unknown names fall back to the flower.
    pub(crate) fn select_shape(&mut self, name: String) -> Task<Message> {
        let shape = shape::from_name(&name);
        if self.config.appearance.shapes.shape == shape.name() {
            return Task::none();
        }
        self.config.appearance.shapes.shape = shape.name().to_owned();
        self.mark_dirty();
        Task::none()
    }

    /// Live corner multiplier; every change is saved.
    pub(crate) fn preview_corners(&mut self, value: f32) {
        let value = shape::corner_scale(value);
        if (self.config.appearance.shapes.corners - value).abs() < 0.001 {
            return;
        }
        self.config.appearance.shapes.corners = value;
        self.mark_dirty();
    }

    /// Restore the default shape and corners.
    pub(crate) fn reset_shapes(&mut self) {
        let defaults = ConfigShapes::default();
        if self.config.appearance.shapes == defaults {
            return;
        }
        self.config.appearance.shapes = defaults;
        self.mark_dirty();
    }
}

#[cfg(test)]
#[path = "shapes/tests.rs"]
mod tests;
