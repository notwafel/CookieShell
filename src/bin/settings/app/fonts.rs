//! Font state: loading families and applying the Fonts page edits.

use iced::Task;

use cookieshell::config::Fonts as ConfigFonts;
use cookieshell::fonts::Fallback;
use cookieshell::theme::{FontKind, Fonts as ThemeFonts};

use super::Settings;
use crate::font_picker::FontPickerState;
use crate::message::Message;
use crate::pages::appearance::AppearanceTab;
use crate::pages::fonts::FontToggle;

/// Installed families plus load state; starts as the fallback list.
#[derive(Debug, Clone)]
pub struct FontsState {
    pub families: Vec<String>,
    pub fallback: Fallback,
    pub loaded: bool,
    /// A catalog load is in flight, so a second one is not spawned.
    pub loading: bool,
}

impl FontsState {
    pub fn fallback(fonts: &ThemeFonts) -> Self {
        Self {
            families: cookieshell::fonts::fallback_families(&current_families(fonts)),
            fallback: Fallback::Missing,
            loaded: false,
            loading: false,
        }
    }

    /// One-line note when `fc-list` could not provide the list.
    pub fn fallback_note(&self) -> Option<&'static str> {
        if !self.loaded {
            return None;
        }
        match self.fallback {
            Fallback::None => None,
            Fallback::Missing => Some("fc-list unavailable; showing defaults"),
            Fallback::Empty => Some("fc-list found no fonts; showing defaults"),
        }
    }

    /// Note when rounded letters are on but no rounded family is installed.
    pub fn rounded_note(&self, rounded_letters: bool) -> Option<&'static str> {
        (self.loaded
            && rounded_letters
            && cookieshell::fonts::rounded_family(&self.families).is_none())
        .then_some("No rounded family installed")
    }
}

/// The six configured picks, in `FontKind::ALL` order.
fn current_families(fonts: &ThemeFonts) -> Vec<String> {
    FontKind::ALL
        .iter()
        .map(|kind| kind.family(fonts).to_owned())
        .collect()
}

/// Whether `[bar].font` is a legacy override worth clearing; the default
/// `"Inter"` already matches `appearance.fonts.text`.
fn legacy_bar_font(font: &str) -> bool {
    let font = font.trim();
    !font.is_empty() && font != ConfigFonts::default().text
}

impl Settings {
    /// Font messages; every other message is ignored.
    pub(crate) fn update_fonts(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::FontsSizeChanged(percent) => {
                self.set_font_size(percent);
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
                self.reset_fonts();
                Task::none()
            }
            Message::FontsLoaded => {
                self.apply_catalog();
                self.fonts.loading = false;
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
        if self.fonts.loaded || self.fonts.loading {
            return Task::none();
        }
        self.fonts.loading = true;
        let current = current_families(&self.theme.fonts);
        Task::perform(cookieshell::fonts::catalog(current), |_| {
            Message::FontsLoaded
        })
    }

    fn apply_catalog(&mut self) {
        if let Some(catalog) = cookieshell::fonts::cached() {
            self.fonts.families = catalog.families.clone();
            self.fonts.fallback = catalog.fallback;
            self.fonts.loaded = true;
        }
    }

    /// Live slider change; every change is saved and the debounce coalesces.
    fn set_font_size(&mut self, percent: f32) {
        let percent = (percent.round() as u32).clamp(80, 140);
        if self.config.appearance.fonts.size_percent == percent {
            return;
        }
        self.config.appearance.fonts.size_percent = percent;
        self.mark_dirty();
    }

    fn set_font_toggle(&mut self, toggle: FontToggle, value: bool) {
        {
            let fonts = &mut self.config.appearance.fonts;
            let slot = match toggle {
                FontToggle::EmphasizedHeadings => &mut fonts.emphasized_headings,
                FontToggle::RoundedLetters => &mut fonts.rounded_letters,
            };
            if *slot == value {
                return;
            }
            *slot = value;
        }
        self.mark_dirty();
    }

    fn reset_fonts(&mut self) {
        let defaults = ConfigFonts::default();
        let had_bar_font = legacy_bar_font(&self.config.bar.font);
        if self.config.appearance.fonts == defaults && !had_bar_font {
            return;
        }
        self.config.appearance.fonts = defaults;
        self.config.bar.font.clear();
        self.mark_dirty();
    }

    fn pick_font(&mut self, family: String) {
        let Some(picker) = self.font_picker.take() else {
            return;
        };
        // `[bar].font` is the legacy Text family; picking a Text face makes the
        // appearance value authoritative.
        let cleared = picker.kind == FontKind::Text && legacy_bar_font(&self.config.bar.font);
        if cleared {
            self.config.bar.font.clear();
        }
        let changed = {
            let fonts = &mut self.config.appearance.fonts;
            let slot = match picker.kind {
                FontKind::Title => &mut fonts.titles,
                FontKind::Text => &mut fonts.text,
                FontKind::Description => &mut fonts.descriptions,
                FontKind::Number => &mut fonts.numbers,
                FontKind::Monospace => &mut fonts.monospace,
                FontKind::Icon => &mut fonts.icons,
            };
            if *slot == family {
                false
            } else {
                *slot = family;
                true
            }
        };
        if changed || cleared {
            self.mark_dirty();
        }
    }
}
