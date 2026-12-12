//! Font state: loading families and applying the Fonts page edits.

use iced::Task;

use cookieshell::config::Fonts as ConfigFonts;
use cookieshell::theme::{FontKind, Theme, resolve_dynamic};

use super::Settings;
use crate::font_picker::FontPickerState;
use crate::message::Message;
use crate::pages::appearance::AppearanceTab;
use crate::pages::fonts::FontToggle;

/// Installed families plus load state; starts as the fallback list.
#[derive(Debug, Clone)]
pub struct FontsState {
    pub families: Vec<String>,
    pub fallback: bool,
    pub loaded: bool,
}

impl FontsState {
    pub fn fallback(fonts: &ConfigFonts) -> Self {
        Self {
            families: crate::fonts::fallback_families(&current_families(fonts)),
            fallback: true,
            loaded: false,
        }
    }
}

/// The six configured picks, for the fallback list.
fn current_families(fonts: &ConfigFonts) -> Vec<String> {
    vec![
        fonts.titles.clone(),
        fonts.text.clone(),
        fonts.descriptions.clone(),
        fonts.numbers.clone(),
        fonts.monospace.clone(),
        fonts.icons.clone(),
    ]
}

impl Settings {
    /// Font messages; every other message is ignored.
    pub(crate) fn update_fonts(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::FontsSizeChanged(percent) => {
                self.set_font_size(percent);
                Task::none()
            }
            Message::CommitFontSize => {
                self.mark_dirty();
                Task::none()
            }
            Message::FontsToggle(toggle, value) => {
                self.set_font_toggle(toggle, value);
                Task::none()
            }
            Message::OpenFontPicker(kind) => {
                self.font_picker = Some(FontPickerState::new(kind));
                self.load_fonts()
            }
            Message::FontPickerSearch(search) => {
                if let Some(picker) = &mut self.font_picker {
                    picker.search = search;
                }
                Task::none()
            }
            Message::FontPicked(family) => {
                self.pick_font(family);
                Task::none()
            }
            Message::CloseFontPicker => {
                self.font_picker = None;
                Task::none()
            }
            Message::ResetFonts => {
                self.config.appearance.fonts = ConfigFonts::default();
                self.mark_dirty();
                Task::none()
            }
            Message::FontsLoaded => {
                self.apply_catalog();
                Task::none()
            }
            _ => Task::none(),
        }
    }

    /// Start loading families when the Fonts tab opens.
    pub(crate) fn open_tab(&mut self, tab: AppearanceTab) -> Task<Message> {
        if tab == AppearanceTab::Fonts {
            self.load_fonts()
        } else {
            Task::none()
        }
    }

    /// Close the font picker, then the profile modal; true when one closed.
    pub(crate) fn close_modal(&mut self) -> bool {
        if self.font_picker.take().is_some() {
            return true;
        }
        self.profile.take().is_some()
    }

    fn load_fonts(&mut self) -> Task<Message> {
        if self.fonts.loaded {
            return Task::none();
        }
        let current = current_families(&self.config.appearance.fonts);
        Task::perform(crate::fonts::catalog(current), |_| Message::FontsLoaded)
    }

    fn apply_catalog(&mut self) {
        if let Some(catalog) = crate::fonts::cached() {
            self.fonts.families = catalog.families.clone();
            self.fonts.fallback = catalog.fallback;
            self.fonts.loaded = true;
        }
    }

    /// Live slider preview: rebuild the theme but do not save.
    fn set_font_size(&mut self, percent: f32) {
        let percent = (percent.round() as u32).clamp(80, 140);
        if self.config.appearance.fonts.size_percent == percent {
            return;
        }
        self.config.appearance.fonts.size_percent = percent;
        self.theme = Theme::from_config_with(&self.config, resolve_dynamic(&self.config));
    }

    fn set_font_toggle(&mut self, toggle: FontToggle, value: bool) {
        let fonts = &mut self.config.appearance.fonts;
        match toggle {
            FontToggle::EmphasizedHeadings => fonts.emphasized_headings = value,
            FontToggle::RoundedLetters => fonts.rounded_letters = value,
        }
        self.mark_dirty();
    }

    fn pick_font(&mut self, family: String) {
        let Some(picker) = self.font_picker.take() else {
            return;
        };
        let fonts = &mut self.config.appearance.fonts;
        match picker.kind {
            FontKind::Title => fonts.titles = family,
            FontKind::Text => fonts.text = family,
            FontKind::Description => fonts.descriptions = family,
            FontKind::Number => fonts.numbers = family,
            FontKind::Monospace => fonts.monospace = family,
            FontKind::Icon => fonts.icons = family,
        }
        self.mark_dirty();
    }
}
