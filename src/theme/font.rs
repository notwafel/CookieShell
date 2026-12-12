//! Font kinds, family lookup and the `'static` interner iced needs.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use iced::Font;
use iced::font::{Family, Weight};

use super::Fonts;

/// Which configured family a piece of text uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FontKind {
    Title,
    Text,
    Description,
    Number,
    Monospace,
    Icon,
}

impl FontKind {
    /// Every kind, in picker order.
    pub const ALL: [Self; 6] = [
        Self::Title,
        Self::Text,
        Self::Description,
        Self::Number,
        Self::Monospace,
        Self::Icon,
    ];

    /// Row label shared by the page and the picker.
    pub fn label(self) -> &'static str {
        match self {
            Self::Title => "Titles",
            Self::Text => "Text",
            Self::Description => "Descriptions",
            Self::Number => "Numbers",
            Self::Monospace => "Monospace",
            Self::Icon => "Icon font",
        }
    }

    /// The family configured for this kind.
    pub fn family(self, fonts: &Fonts) -> &str {
        match self {
            Self::Title => &fonts.titles,
            Self::Text => &fonts.text,
            Self::Description => &fonts.descriptions,
            Self::Number => &fonts.numbers,
            Self::Monospace => &fonts.monospace,
            Self::Icon => &fonts.icons,
        }
    }
}

/// iced wants `&'static str`; intern each family name once per process.
fn intern(name: &str) -> &'static str {
    static NAMES: OnceLock<Mutex<HashMap<String, &'static str>>> = OnceLock::new();
    let names = NAMES.get_or_init(|| Mutex::new(HashMap::new()));
    let mut names = match names.lock() {
        Ok(names) => names,
        Err(poisoned) => poisoned.into_inner(),
    };
    if let Some(existing) = names.get(name) {
        return existing;
    }
    let leaked: &'static str = Box::leak(name.to_owned().into_boxed_str());
    names.insert(name.to_owned(), leaked);
    leaked
}

/// A font in `family`; an empty name keeps the default sans-serif.
pub fn font_for(family: &str, weight: Weight) -> Font {
    let family = family.trim();
    if family.is_empty() {
        return Font {
            weight,
            ..Font::DEFAULT
        };
    }
    Font {
        family: Family::Name(intern(family)),
        weight,
        ..Font::DEFAULT
    }
}
