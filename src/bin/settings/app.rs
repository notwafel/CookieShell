//! Settings app state, construction, view and subscriptions.

mod appearance;
mod components;
mod cursors;
mod fonts;
mod infinity;
mod messages;
mod overlays;
mod profile;
mod shapes;
mod terminal;
mod window;
mod windows;

use std::path::{Path, PathBuf};
use std::time::Instant;

use iced::widget::{column, container, row};
use iced::window::Id;
use iced::{Element, Length, Subscription};

use cookieshell::config::Config;
use cookieshell::services::hostinfo::{self, HostInfo};
use cookieshell::theme::{Palette, Theme};

use crate::design;
use crate::desktops::{FieldError, Row};
use crate::font_picker::FontPickerState;
use crate::home;
use crate::message::Message;
use crate::pages::appearance::AppearanceTab;
use crate::pages::desktop::DesktopTab;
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
    pub desktop_tab: DesktopTab,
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
    /// Cursor themes; scanned when the Cursors tab opens.
    pub cursor_themes: Vec<crate::cursors::CursorTheme>,
    /// Why the last cursor env write failed, shown on the Cursors page.
    pub cursors_error: Option<String>,
    /// Why the last Fastfetch or shell-init write failed.
    pub terminal_error: Option<String>,
    /// Desktop rows as typed; committed to the config only when they validate.
    pub desktop_rows: Vec<Row>,
    /// Last validation problems, shown inline on the Infinity Desktop page.
    pub desktop_errors: Vec<FieldError>,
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
        let mut desktop_rows = crate::desktops::rows(&config.desktops.items);
        if desktop_rows.is_empty() {
            crate::desktops::reset(&mut desktop_rows);
        }
        let desktop_errors = crate::desktops::commit(&desktop_rows)
            .err()
            .unwrap_or_default();
        Self {
            fonts: FontsState::fallback(&theme.fonts),
            config,
            theme,
            page: Page::default(),
            appearance_tab: AppearanceTab::default(),
            desktop_tab: DesktopTab::default(),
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
            cursor_themes: Vec::new(),
            cursors_error: None,
            terminal_error: None,
            desktop_rows,
            desktop_errors,
        }
    }

    pub fn view(&self, _id: Id) -> Element<'_, Message> {
        let body: Element<'_, Message> = match self.page {
            Page::Home => home::view(self),
            Page::Appearance => pages::appearance::view(self),
            Page::Desktop => pages::desktop::view(self),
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
    ///
    /// The Fastfetch config bakes the accent hex, so an accent change while the
    /// preview is enabled and colored regenerates it.
    pub(crate) fn refresh_theme(&mut self) {
        let accent = self.theme.palette.accent;
        self.theme = Theme::from_config_with(&self.config, self.dynamic.clone());
        if self.theme.palette.accent == accent {
            return;
        }
        let preset = &self.config.terminal.fastfetch;
        if !preset.enabled || !preset.theme_colors {
            return;
        }
        if let Err(error) = crate::fastfetch::write(&self.home, preset, &self.theme) {
            self.terminal_error =
                Some(format!("Nie można zapisać konfiguracji terminala: {error}"));
        }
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
