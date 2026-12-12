//! Window and shell shadow edits from the Windows page.

use cookieshell::config::Windows as ConfigWindows;

use super::Settings;

impl Settings {
    /// Live border thickness; every change is saved.
    pub(crate) fn preview_window_border(&mut self, value: f32) {
        let value = px(value, 8, ConfigWindows::default().border);
        self.edit_windows(|windows| windows.border = value);
    }

    /// Live corner radius; every change is saved.
    pub(crate) fn preview_window_corner_radius(&mut self, value: f32) {
        let value = px(value, 32, ConfigWindows::default().corner_radius);
        self.edit_windows(|windows| windows.corner_radius = value);
    }

    pub(crate) fn set_window_shadows(&mut self, value: bool) {
        self.edit_windows(|windows| windows.shadows = value);
    }

    /// Live shadow thickness; every change is saved.
    pub(crate) fn preview_window_shadow_thickness(&mut self, value: f32) {
        let value = px(value, 32, ConfigWindows::default().shadow_thickness);
        self.edit_windows(|windows| windows.shadow_thickness = value);
    }

    /// Live shadow opacity; every change is saved.
    pub(crate) fn preview_window_shadow_intensity(&mut self, value: f32) {
        let value = percent(value, ConfigWindows::default().shadow_intensity);
        self.edit_windows(|windows| windows.shadow_intensity = value);
    }

    pub(crate) fn set_shell_shadows(&mut self, value: bool) {
        self.edit_windows(|windows| windows.shell_shadows = value);
    }

    pub(crate) fn set_shell_bar(&mut self, value: bool) {
        self.edit_windows(|windows| windows.shell_bar = value);
    }

    pub(crate) fn set_shell_panels(&mut self, value: bool) {
        self.edit_windows(|windows| windows.shell_panels = value);
    }

    pub(crate) fn set_shell_widgets(&mut self, value: bool) {
        self.edit_windows(|windows| windows.shell_widgets = value);
    }

    pub(crate) fn set_shell_notifications(&mut self, value: bool) {
        self.edit_windows(|windows| windows.shell_notifications = value);
    }

    /// Live shell shadow thickness; every change is saved.
    pub(crate) fn preview_shell_thickness(&mut self, value: f32) {
        let value = px(value, 32, ConfigWindows::default().shell_thickness);
        self.edit_windows(|windows| windows.shell_thickness = value);
    }

    /// Live shell shadow opacity; every change is saved.
    pub(crate) fn preview_shell_intensity(&mut self, value: f32) {
        let value = percent(value, ConfigWindows::default().shell_intensity);
        self.edit_windows(|windows| windows.shell_intensity = value);
    }

    pub(crate) fn reset_windows(&mut self) {
        let defaults = ConfigWindows::default();
        if self.config.appearance.windows == defaults {
            return;
        }
        self.config.appearance.windows = defaults;
        self.mark_dirty();
    }

    /// Apply `edit` and mark the config dirty only when a field changed.
    fn edit_windows(&mut self, edit: impl FnOnce(&mut ConfigWindows)) {
        let mut windows = self.config.appearance.windows.clone();
        edit(&mut windows);
        if windows == self.config.appearance.windows {
            return;
        }
        self.config.appearance.windows = windows;
        self.mark_dirty();
    }
}

/// Round a slider value to whole pixels, clamped to `0..=max`.
fn px(value: f32, max: u32, fallback: u32) -> u32 {
    if value.is_finite() {
        (value.round().max(0.0) as u32).min(max)
    } else {
        fallback
    }
}

/// Round a slider value to whole percent, clamped to `0..=100`.
fn percent(value: f32, fallback: i32) -> i32 {
    if value.is_finite() {
        value.round().clamp(0.0, 100.0) as i32
    } else {
        fallback
    }
}

#[cfg(test)]
#[path = "windows/tests.rs"]
mod tests;
