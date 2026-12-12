//! Appearance tabs, palette selection and the wallpaper path.

use iced::Task;

use super::Settings;
use crate::message::Message;
use crate::pages::appearance::AppearanceTab;

impl Settings {
    /// Switch the Appearance tab; opening Fonts starts its catalog load and
    /// opening Cursors rescans the icon directories.
    pub(crate) fn select_tab(&mut self, tab: AppearanceTab) -> Task<Message> {
        self.appearance_tab = tab;
        if tab == AppearanceTab::Cursors {
            self.cursor_themes = crate::cursors::scan_default();
        }
        self.open_tab(tab)
    }

    /// Choose a palette by name; `dynamic` samples the wallpaper once.
    pub(crate) fn select_palette(&mut self, name: String) -> Task<Message> {
        if self
            .config
            .appearance
            .colors
            .palette
            .eq_ignore_ascii_case(&name)
        {
            return Task::none();
        }
        self.config.appearance.colors.palette = name;
        if self
            .config
            .appearance
            .colors
            .palette
            .eq_ignore_ascii_case("dynamic")
        {
            self.refresh_dynamic();
        }
        self.mark_dirty();
        Task::none()
    }

    /// Typing only updates the config; the debounce or submit samples the file.
    pub(crate) fn wallpaper_changed(&mut self, path: String) -> Task<Message> {
        self.config.appearance.colors.wallpaper = path;
        self.mark_dirty();
        Task::none()
    }

    pub(crate) fn commit_wallpaper(&mut self) -> Task<Message> {
        self.refresh_dynamic();
        self.mark_dirty();
        Task::none()
    }
}
