//! Window lifecycle, saving and flushing.

use std::time::Instant;

use iced::Task;
use iced::window::Id;

use cookieshell::config;

use super::Settings;
use crate::message::Message;
use crate::save;

impl Settings {
    pub(crate) fn window_closed(&mut self, id: Id) -> Task<Message> {
        if self.window == Some(id) || self.window.is_none() {
            // The window is already gone; save a pending edit, then exit.
            let _ = self.flush();
            iced::exit()
        } else {
            Task::none()
        }
    }

    /// Escape closes the modal first, then the window.
    pub(crate) fn escape(&mut self) -> Task<Message> {
        if self.close_modal() {
            return Task::none();
        }
        self.close_window()
    }

    /// Close the window, flushing a pending save first. A save error keeps the
    /// window open so the footer can show it.
    fn close_window(&mut self) -> Task<Message> {
        if let Some(error) = self.flush() {
            self.footer = Some(error);
            return self.redraw();
        }
        match self.window {
            Some(id) => iced::window::close(id),
            None => iced::exit(),
        }
    }

    /// Save a pending edit; returns the error message on failure.
    fn flush(&mut self) -> Option<String> {
        if !save::should_flush_on_close(&self.save) {
            return None;
        }
        match save::save(&self.config, &config::path(), &mut self.save) {
            Ok(normalized) => {
                self.config = normalized;
                self.fonts.committed_size = self.config.appearance.fonts.size_percent;
                None
            }
            Err(error) => Some(format!("Nie zapisano configu: {error}")),
        }
    }

    fn redraw(&self) -> Task<Message> {
        match self.window {
            Some(id) => Task::done(Message::RedrawWindow(id)),
            None => Task::none(),
        }
    }

    pub(crate) fn save_tick(&mut self) -> Task<Message> {
        let now = Instant::now();
        if !save::should_save(now, self.save.last_edit, self.save.dirty) {
            return Task::none();
        }
        // The debounce also commits a typed wallpaper path, once.
        let resampled = self.refresh_dynamic();
        let previous = self.footer.clone();
        match save::save(&self.config, &config::path(), &mut self.save) {
            Ok(normalized) => {
                self.config = normalized;
                self.fonts.committed_size = self.config.appearance.fonts.size_percent;
                self.footer = None;
            }
            Err(error) => {
                self.footer = Some(format!("Nie zapisano configu: {error}"));
                // Back off before retrying, so a broken path is not hammered.
                self.save.last_edit = now;
            }
        }
        if self.footer == previous && !resampled {
            Task::none()
        } else {
            self.redraw()
        }
    }
}
