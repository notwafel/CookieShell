//! Profile modal and avatar changes.

use std::path::Path;

use iced::Task;

use super::Settings;
use crate::message::Message;
use crate::profile::{self, ProfileState};

impl Settings {
    pub(crate) fn open_profile(&mut self) -> Task<Message> {
        self.profile = Some(ProfileState::default());
        Task::none()
    }

    pub(crate) fn close_profile(&mut self) -> Task<Message> {
        self.profile = None;
        Task::none()
    }

    pub(crate) fn change_picture(&mut self) -> Task<Message> {
        if let Some(profile) = &mut self.profile {
            profile.error = None;
        }
        profile::pick()
    }

    pub(crate) fn picture_picked(&mut self, result: Result<String, String>) -> Task<Message> {
        match result {
            Ok(path) => self.apply_picture(Path::new(&path)),
            Err(error) => {
                if let Some(profile) = &mut self.profile {
                    profile.manual = true;
                    profile.error = Some(error);
                }
                Task::none()
            }
        }
    }

    pub(crate) fn picture_input_changed(&mut self, value: String) -> Task<Message> {
        if let Some(profile) = &mut self.profile {
            profile.path_input = value;
        }
        Task::none()
    }

    pub(crate) fn apply_picture_input(&mut self) -> Task<Message> {
        let typed = self
            .profile
            .as_ref()
            .map(|profile| profile.path_input.trim().to_owned())
            .unwrap_or_default();
        if typed.is_empty() {
            if let Some(profile) = &mut self.profile {
                profile.error = Some("Podaj ścieżkę do zdjęcia.".to_owned());
            }
            return Task::none();
        }
        let path = profile::expand_tilde(&typed, &self.home);
        self.apply_picture(&path)
    }

    fn apply_picture(&mut self, source: &Path) -> Task<Message> {
        match profile::apply_picture(source, &self.home) {
            Ok(()) => {
                self.avatar = profile::read_face(&self.home);
                self.profile = None;
            }
            Err(error) => {
                if let Some(profile) = &mut self.profile {
                    profile.manual = true;
                    profile.error = Some(error);
                }
            }
        }
        Task::none()
    }
}
