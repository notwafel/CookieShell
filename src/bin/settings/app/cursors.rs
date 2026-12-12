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

    /// The config save and the env file are separate; a failure surfaces in
    /// the footer without losing the edit.
    fn apply_cursors(&mut self) {
        let size = self.config.appearance.cursors.size;
        let theme = self.config.appearance.cursors.theme.clone();
        if let Err(error) = cursors::apply(&self.home, &theme, size) {
            self.footer = Some(format!("Nie można zapisać env kursorów: {error}"));
        }
    }
}

#[cfg(test)]
#[path = "cursors/tests.rs"]
mod tests;
