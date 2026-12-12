//! Components page edits: the icons switch and slider previews.

use iced::Task;

use cookieshell::config::Components as ConfigComponents;

use super::Settings;
use crate::message::Message;
use crate::pages::appearance::AppearanceTab;
use crate::pages::components::ComponentToggle;

impl Settings {
    pub(crate) fn toggle_component(&mut self, toggle: ComponentToggle) {
        {
            let components = &mut self.config.appearance.components;
            let slot = match toggle {
                ComponentToggle::IconsInSwitches => &mut components.icons_in_switches,
            };
            *slot = !*slot;
        }
        self.mark_dirty();
    }

    /// Live slider preview: rebuild the theme but do not save.
    pub(crate) fn preview_slider_thickness(&mut self, value: f32) {
        let fallback = ConfigComponents::default().slider_thickness;
        let value = if value.is_finite() {
            value.clamp(0.5, 2.0)
        } else {
            fallback
        };
        if (self.config.appearance.components.slider_thickness - value).abs() < 0.001 {
            return;
        }
        self.config.appearance.components.slider_thickness = value;
        self.refresh_theme();
    }

    /// Persist the previewed thickness; a release without a change writes nothing.
    pub(crate) fn commit_slider_thickness(&mut self) {
        let value = self.config.appearance.components.slider_thickness;
        if (value - self.committed_slider_thickness).abs() < 0.001 {
            return;
        }
        self.committed_slider_thickness = value;
        self.mark_dirty();
    }

    pub(crate) fn set_wavy_progress(&mut self, value: bool) {
        if self.config.appearance.components.wavy_progress == value {
            return;
        }
        self.config.appearance.components.wavy_progress = value;
        self.mark_dirty();
    }

    /// Live thickness preview; the progress bar is rebuilt from the theme.
    pub(crate) fn preview_progress_thickness(&mut self, value: f32) {
        let fallback = ConfigComponents::default().progress_thickness;
        let rounded = if value.is_finite() {
            value.round() as u32
        } else {
            fallback
        };
        let value = rounded.clamp(1, 12);
        if self.config.appearance.components.progress_thickness == value {
            return;
        }
        self.config.appearance.components.progress_thickness = value;
        self.refresh_theme();
    }

    /// Persist the previewed progress thickness.
    pub(crate) fn commit_progress_thickness(&mut self) {
        let value = self.config.appearance.components.progress_thickness;
        if value == self.committed_progress_thickness {
            return;
        }
        self.committed_progress_thickness = value;
        self.mark_dirty();
    }

    pub(crate) fn reset_components(&mut self) {
        let defaults = ConfigComponents::default();
        if self.config.appearance.components == defaults {
            return;
        }
        self.config.appearance.components = defaults;
        self.committed_slider_thickness = self.config.appearance.components.slider_thickness;
        self.committed_progress_thickness = self.config.appearance.components.progress_thickness;
        self.mark_dirty();
    }

    pub(crate) fn open_shapes(&mut self) -> Task<Message> {
        self.appearance_tab = AppearanceTab::Shapes;
        Task::none()
    }
}

#[cfg(test)]
#[path = "components/tests.rs"]
mod tests;
