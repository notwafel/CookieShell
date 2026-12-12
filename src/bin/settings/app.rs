//! Settings app state, update and view.

mod fonts;
mod overlays;

use std::path::{Path, PathBuf};
use std::time::Instant;

use iced::widget::{column, container, row};
use iced::window::Id;
use iced::{Element, Length, Subscription, Task};

use cookieshell::config::{self, Config};
use cookieshell::services::hostinfo::{self, HostInfo};
use cookieshell::theme::{Theme, resolve_dynamic};

use crate::design;
use crate::font_picker::FontPickerState;
use crate::home;
use crate::message::Message;
use crate::pages::appearance::AppearanceTab;
use crate::pages::{self, Page};
use crate::profile::{self, ProfileState};
use crate::rail;
use crate::save::{self, SaveState};

use self::fonts::FontsState;

/// Everything the settings window holds.
pub struct Settings {
    pub config: Config,
    pub theme: Theme,
    pub page: Page,
    pub appearance_tab: AppearanceTab,
    pub profile: Option<ProfileState>,
    /// Id of the app window, for `Escape`.
    pub window: Option<Id>,
    pub save: SaveState,
    /// Save error shown under the page body.
    pub footer: Option<String>,
    pub user: String,
    pub home: PathBuf,
    pub host: HostInfo,
    pub avatar: Option<iced::widget::image::Handle>,
    /// Installed font families, loaded once per process.
    pub fonts: FontsState,
    pub font_picker: Option<FontPickerState>,
}

impl Settings {
    pub fn new(config: Config) -> Self {
        let theme = Theme::from_config_with(&config, resolve_dynamic(&config));
        let user = std::env::var("USER")
            .ok()
            .filter(|user| !user.is_empty())
            .unwrap_or_else(|| "user".to_owned());
        let home = profile::home_dir();
        let avatar = profile::read_face(&home);
        Self {
            fonts: FontsState::fallback(&config.appearance.fonts),
            config,
            theme,
            page: Page::default(),
            appearance_tab: AppearanceTab::default(),
            profile: None,
            window: None,
            save: SaveState::default(),
            footer: None,
            user,
            home,
            host: hostinfo::read(),
            avatar,
            font_picker: None,
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::WindowClosed(id) => {
                if self.window == Some(id) || self.window.is_none() {
                    // The window is already gone; save a pending edit, then exit.
                    let _ = self.flush();
                    iced::exit()
                } else {
                    Task::none()
                }
            }
            Message::Escape => self.escape(),
            Message::Navigate(page) => {
                self.page = pages::navigate(self.page, page);
                Task::none()
            }
            Message::OpenProfile => {
                self.profile = Some(ProfileState::default());
                Task::none()
            }
            Message::CloseProfile => {
                self.profile = None;
                Task::none()
            }
            Message::ChangePicture => {
                if let Some(profile) = &mut self.profile {
                    profile.error = None;
                }
                profile::pick()
            }
            Message::PicturePicked(Ok(path)) => self.apply_picture(Path::new(&path)),
            Message::PicturePicked(Err(error)) => {
                if let Some(profile) = &mut self.profile {
                    profile.manual = true;
                    profile.error = Some(error);
                }
                Task::none()
            }
            Message::PictureInputChanged(value) => {
                if let Some(profile) = &mut self.profile {
                    profile.path_input = value;
                }
                Task::none()
            }
            Message::ApplyPictureInput => {
                let typed = self
                    .profile
                    .as_ref()
                    .map(|profile| profile.path_input.trim().to_owned())
                    .unwrap_or_default();
                if typed.is_empty() {
                    if let Some(profile) = &mut self.profile {
                        profile.error = Some("Podaj ścieżkę do zdjęcia.".to_owned());
                    }
                    Task::none()
                } else {
                    self.apply_picture(&profile::expand_tilde(&typed, &self.home))
                }
            }
            Message::SaveTick => self.save_tick(),
            Message::AppearanceTab(tab) => {
                self.appearance_tab = tab;
                self.open_tab(tab)
            }
            Message::PaletteSelected(name) => self.select_palette(name),
            Message::WallpaperChanged(path) => {
                self.config.appearance.colors.wallpaper = path;
                self.mark_dirty();
                Task::none()
            }
            other => self.update_fonts(other),
        }
    }

    pub fn view(&self, _id: Id) -> Element<'_, Message> {
        let body: Element<'_, Message> = match self.page {
            Page::Home => home::view(self),
            Page::Appearance => pages::appearance::view(self),
            page => pages::placeholder(page, &self.theme),
        };
        let layout = row![
            rail::view(self.page, &self.user, self.avatar.as_ref(), &self.theme),
            body
        ]
        .height(Length::Fill)
        .width(Length::Fill);

        let mut page = column![
            container(layout)
                .padding(design::PAGE_PADDING)
                .width(Length::Fill)
                .height(Length::Fill)
        ]
        .height(Length::Fill);
        if let Some(footer) = &self.footer {
            page = page.push(design::footer(footer, &self.theme));
        }
        let card = design::window_card(page, &self.theme);
        let root: Element<'_, Message> = container(card)
            .padding(design::WINDOW_MARGIN)
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
        self.overlay(root)
    }

    pub(crate) fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            iced::event::listen().filter_map(|event| match event {
                iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                    key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
                    ..
                }) => Some(Message::Escape),
                _ => None,
            }),
            iced::window::close_events().map(Message::WindowClosed),
            iced::time::every(save::SAVE_TICK).map(|_| Message::SaveTick),
        ])
    }

    /// Escape closes the modal first, then the window.
    fn escape(&mut self) -> Task<Message> {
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

    /// Mark the config edited: restart the debounce and rebuild the theme.
    pub(crate) fn mark_dirty(&mut self) {
        self.save.dirty = true;
        self.save.last_edit = Instant::now();
        self.theme = Theme::from_config_with(&self.config, resolve_dynamic(&self.config));
    }

    /// Choose a palette by name; `dynamic` samples the wallpaper.
    fn select_palette(&mut self, name: String) -> Task<Message> {
        if self.config.appearance.colors.palette == name {
            return Task::none();
        }
        self.config.appearance.colors.palette = name;
        self.mark_dirty();
        Task::none()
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

    fn save_tick(&mut self) -> Task<Message> {
        let now = Instant::now();
        if !save::should_save(now, self.save.last_edit, self.save.dirty) {
            return Task::none();
        }
        let previous = self.footer.clone();
        match save::save(&self.config, &config::path(), &mut self.save) {
            Ok(normalized) => {
                self.config = normalized;
                self.footer = None;
            }
            Err(error) => {
                self.footer = Some(format!("Nie zapisano configu: {error}"));
                // Back off before retrying, so a broken path is not hammered.
                self.save.last_edit = now;
            }
        }
        if self.footer == previous {
            Task::none()
        } else {
            self.redraw()
        }
    }
}

#[cfg(test)]
#[path = "app/tests.rs"]
mod tests;
