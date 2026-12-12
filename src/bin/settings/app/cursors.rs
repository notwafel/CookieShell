//! Cursor size and theme edits; each commit rewrites the env file.

use cookieshell::config::Cursors as ConfigCursors;

use super::Settings;
use crate::cursors;

impl Settings {
    /// Live size change: clamp, rewrite the env and save.
    pub(crate) fn preview_cursor_size(&mut self, value: f32) {
        let size = cursors::clamp_size(value);
        if self.config.appearance.cursors.size == size {
            return;
        }
        self.config.appearance.cursors.size = size;
        self.apply_cursors();
        self.mark_dirty();
    }

    pub(crate) fn select_cursor_theme(&mut self, theme: String) {
        if self.config.appearance.cursors.theme == theme {
            return;
        }
        self.config.appearance.cursors.theme = theme;
        self.apply_cursors();
        self.mark_dirty();
    }

    pub(crate) fn reset_cursors(&mut self) {
        let defaults = ConfigCursors::default();
        if self.config.appearance.cursors == defaults {
            return;
        }
        self.config.appearance.cursors = defaults;
        self.apply_cursors();
        self.mark_dirty();
    }

    /// The config save and the env file are separate; an env failure is shown
    /// on the Cursors page and is not cleared by a later config save.
    fn apply_cursors(&mut self) {
        let size = self.config.appearance.cursors.size;
        let result = cursors::apply(&self.home, &self.config.appearance.cursors.theme, size);
        self.cursors_error = result
            .err()
            .map(|error| format!("Cannot write the cursor environment: {error}"));
    }
}

#[cfg(test)]
#[path = "cursors/tests.rs"]
mod tests;
