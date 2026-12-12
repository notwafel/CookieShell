//! Infinity Desktop edits: mode, snap-back and the desktop list.

use super::Settings;
use crate::desktops::{self, Field};

impl Settings {
    /// Choose `canvas` or `fixed`; any other name falls back to `canvas`.
    pub(crate) fn select_infinity_mode(&mut self, mode: String) {
        let mode = if mode.eq_ignore_ascii_case("fixed") {
            "fixed"
        } else {
            "canvas"
        };
        if self.config.desktops.mode == mode {
            return;
        }
        self.config.desktops.mode = mode.to_owned();
        self.mark_dirty();
    }

    pub(crate) fn set_snap_back(&mut self, value: bool) {
        if self.config.desktops.snap_back == value {
            return;
        }
        self.config.desktops.snap_back = value;
        self.mark_dirty();
    }

    /// Idle threshold; the slider is already in range, the clamp is a guard.
    pub(crate) fn set_idle_ms(&mut self, value: f32) {
        if !value.is_finite() || !self.config.desktops.snap_back {
            return;
        }
        let value = (value.round() as i64).clamp(200, 3000) as u64;
        if self.config.desktops.idle_ms == value {
            return;
        }
        self.config.desktops.idle_ms = value;
        self.mark_dirty();
    }

    pub(crate) fn set_active_radius(&mut self, value: f32) {
        if !value.is_finite() {
            return;
        }
        let value = (value.round() as f64).clamp(200.0, 2000.0);
        if self.config.desktops.active_radius == value {
            return;
        }
        self.config.desktops.active_radius = value;
        self.mark_dirty();
    }

    pub(crate) fn add_desktop(&mut self) {
        if desktops::add(&mut self.desktop_rows) {
            self.commit_desktops();
        }
    }

    pub(crate) fn remove_desktop(&mut self, index: usize) {
        if desktops::remove(&mut self.desktop_rows, index) {
            self.commit_desktops();
        }
    }

    pub(crate) fn rename_desktop(&mut self, index: usize, name: String) {
        if desktops::rename(&mut self.desktop_rows, index, name) {
            self.commit_desktops();
        }
    }

    pub(crate) fn set_desktop_field(&mut self, index: usize, field: Field, value: String) {
        if desktops::set_field(&mut self.desktop_rows, index, field, value) {
            self.commit_desktops();
        }
    }

    pub(crate) fn reset_desktops(&mut self) {
        desktops::reset(&mut self.desktop_rows);
        self.commit_desktops();
    }

    /// Write the list to the config only when every row validates.
    fn commit_desktops(&mut self) {
        match desktops::commit(&self.desktop_rows) {
            Ok(items) => {
                self.desktop_errors.clear();
                if self.config.desktops.items != items {
                    self.config.desktops.items = items;
                    self.mark_dirty();
                }
            }
            Err(errors) => self.desktop_errors = errors,
        }
    }
}

#[cfg(test)]
#[path = "infinity/tests.rs"]
mod tests;
