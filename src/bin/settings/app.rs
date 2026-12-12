//! Settings app state, construction, view and subscriptions.

mod appearance;
mod components;
mod cursors;
mod fonts;
mod messages;
mod overlays;
mod profile;
mod shapes;
mod window;

use std::path::{Path, PathBuf};
use std::time::Instant;

use iced::widget::{column, container, row};
use iced::window::Id;
use iced::{Element, Length, Subscription};

use cookieshell::config::Config;
use cookieshell::services::hostinfo::{self, HostInfo};
use cookieshell::theme::{Palette, Theme};

use crate::design;
use crate::font_picker::FontPickerState;
use crate::home;
use crate::message::Message;
use crate::pages::appearance::AppearanceTab;
use crate::pages::{self, Page};
use crate::profile::{ProfileState, expand_tilde, home_dir, read_face};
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
    /// Wallpaper sample for the Dynamic preview; refreshed on commit.
    pub dynamic: Option<Palette>,
    /// Wallpaper path `dynamic` was sampled from.
    pub dynamic_path: String,
    /// Why the last wallpaper sample failed, shown on the Dynamic card.
    pub dynamic_error: Option<String>,
    /// Corner multiplier last written to disk, to skip no-op commits.
    pub committed_corners: f32,
    /// Cursor themes scanned once at startup.
    pub cursor_themes: Vec<crate::cursors::CursorTheme>,
    /// Slider and progress values last written to disk.
    pub committed_slider_thickness: f32,
    pub committed_progress_thickness: u32,
    pub committed_cursor_size: u32,
}

impl Settings {
    pub fn new(config: Config) -> Self {
        let home = home_dir();
        let (dynamic, dynamic_error) = sample_wallpaper(&config, &home);
        let theme = Theme::from_config_with(&config, dynamic.clone());
        let dynamic_path = config.appearance.colors.wallpaper.trim().to_owned();
        let user = std::env::var("USER")
            .ok()
            .filter(|user| !user.is_empty())
            .unwrap_or_else(|| "user".to_owned());
        let avatar = read_face(&home);
        let committed_corners =
            cookieshell::theme::shape::corner_scale(config.appearance.shapes.corners);
        let cursor_themes = crate::cursors::scan_default();
        let committed_slider_thickness = config.appearance.components.slider_thickness;
        let committed_progress_thickness = config.appearance.components.progress_thickness;
        let committed_cursor_size = config.appearance.cursors.size;
        Self {
            fonts: FontsState::fallback(&theme.fonts, config.appearance.fonts.size_percent),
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
            dynamic,
            dynamic_path,
            dynamic_error,
            committed_corners,
            cursor_themes,
            committed_slider_thickness,
            committed_progress_thickness,
            committed_cursor_size,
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

    /// Mark the config edited: restart the debounce and rebuild the theme.
    pub(crate) fn mark_dirty(&mut self) {
        self.save.dirty = true;
        self.save.last_edit = Instant::now();
        self.refresh_theme();
    }

    /// Rebuild the theme from the config and the cached wallpaper palette.
    pub(crate) fn refresh_theme(&mut self) {
        self.theme = Theme::from_config_with(&self.config, self.dynamic.clone());
    }

    /// Re-sample the wallpaper when the path changed; true when the cache did.
    pub(crate) fn refresh_dynamic(&mut self) -> bool {
        let path = self.config.appearance.colors.wallpaper.trim().to_owned();
        if self.dynamic_path == path {
            return false;
        }
        let (dynamic, error) = sample_wallpaper(&self.config, &self.home);
        self.dynamic = dynamic;
        self.dynamic_error = error;
        self.dynamic_path = path;
        self.refresh_theme();
        true
    }
}

/// Decode the configured wallpaper once; a missing path is silent, a bad file
/// yields `None` plus the message shown on the Dynamic card.
fn sample_wallpaper(config: &Config, home: &Path) -> (Option<Palette>, Option<String>) {
    let raw = config.appearance.colors.wallpaper.trim();
    if raw.is_empty() {
        return (None, None);
    }
    let path = expand_tilde(raw, home);
    match cookieshell::theme::dynamic::from_path(&path) {
        Some(palette) => (Some(palette), None),
        None => (
            None,
            Some(format!("Nie można odczytać tapety {}.", path.display())),
        ),
    }
}

#[cfg(test)]
#[path = "app/tests.rs"]
mod tests;
