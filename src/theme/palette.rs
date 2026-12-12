//! Named color palettes offered by the settings app.
//!
//! Colors are hex strings parsed by [`super::parse_color`], so a palette and a
//! hand-written `[bar]` section use the same format. `gray` is the default and
//! is not shown as a card next to the others.

/// One named palette: dark tinted background, light text, one accent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Named {
    pub name: &'static str,
    pub background: &'static str,
    pub foreground: &'static str,
    pub muted: &'static str,
    pub accent: &'static str,
    pub border: &'static str,
}

/// Default palette name; also what an unknown name falls back to.
pub const DEFAULT_NAME: &str = "gray";

const BORDER: &str = "#ffffff1a";

macro_rules! palette {
    ($name:literal, $bg:literal, $fg:literal, $muted:literal, $accent:expr) => {
        Named {
            name: $name,
            background: $bg,
            foreground: $fg,
            muted: $muted,
            accent: $accent,
            border: BORDER,
        }
    };
}

/// Every palette the settings app lists, in display order.
pub const ALL: &[Named] = &[
    palette!("navy", "#10141fdd", "#f2f4fa", "#9aa3b5", "#6f8cff"),
    palette!("christmas", "#1a0f12dd", "#f7eeee", "#b59a9d", "#e5484d"),
    palette!("ocean", "#0d1a22dd", "#eef5f9", "#93a9b4", "#3aa6d8"),
    palette!("sky", "#101822dd", "#eef3fa", "#96a3b8", "#7cc4ff"),
    palette!("teal", "#0b1b1add", "#ecf7f5", "#8fb3ae", "#2ec4b6"),
    palette!("mint", "#0e1b15dd", "#eef8f2", "#91b3a3", "#6ee7b7"),
    palette!("forest", "#0d1a10dd", "#eef7ef", "#94b09a", "#4ade80"),
    palette!("lime", "#151c0ddd", "#f4f8e8", "#a8b48e", "#a3e635"),
    palette!("gold", "#1c170bdd", "#faf4e4", "#b6a888", "#f5c451"),
    palette!("sunset", "#1f1210dd", "#fbf0ec", "#b89a90", "#ff8a5b"),
    palette!("ember", "#1f100ddd", "#fbf0ed", "#b8978f", "#ff6b4a"),
    palette!("rose", "#1f1014dd", "#fbf0f3", "#b895a0", "#ff7a9c"),
    palette!("orchid", "#1c1020dd", "#f8f0fb", "#ab96b6", "#c084fc"),
    palette!("violet", "#191126dd", "#f4f0fb", "#a49ab8", "#a78bfa"),
    palette!("arctic", "#0f1a20dd", "#eef6f9", "#93a7b0", "#8fd3e8"),
    palette!("cobalt", "#0f1524dd", "#eef1fa", "#94a0b8", "#5b8cff"),
    palette!("indigo", "#12132add", "#f0f0fb", "#9899b8", "#818cf8"),
    palette!("lavender", "#16122add", "#f3f0fb", "#a09ab8", "#b8a6ff"),
    palette!("plum", "#1e1024dd", "#f8f0fb", "#ac96b6", "#d8a1e8"),
    palette!("cherry", "#200f16dd", "#fbf0f3", "#b895a2", "#ff5f8f"),
    palette!("blush", "#1f1216dd", "#fbf1f3", "#b899a2", "#ffa8b8"),
    palette!("coral", "#1f120fdd", "#fbf1ee", "#b89a93", "#ff7f6e"),
    palette!("peach", "#1f1710dd", "#fbf4ee", "#b8a494", "#ffb38a"),
    palette!("amber", "#1f180bdd", "#fbf6e8", "#b8aa88", "#ffc247"),
    palette!("sand", "#1b1710dd", "#f8f3e8", "#b0a68f", "#e8d5a8"),
    palette!("mocha", "#1a1410dd", "#f8f2ec", "#b0a294", "#c9a27e"),
    palette!("olive", "#191b10dd", "#f5f6e8", "#a6ab8e", "#c3d17a"),
    palette!("sage", "#121a12dd", "#f0f7f0", "#96ac99", "#a8c9a0"),
    palette!("moss", "#101a12dd", "#eef7f0", "#94ac9a", "#8fbf7f"),
    palette!("aqua", "#0b1b1add", "#ecf8f7", "#8fb3b1", "#5eead4"),
    palette!("neon", "#1d0f1ddd", "#fbf0fb", "#b395b3", "#ff4fd8"),
    palette!("rainbow", "#171018dd", "#f8f0f8", "#ad98ad", "#ff6ec7"),
    palette!("catppuccin", "#1e1e2edd", "#cdd6f4", "#9399b2", "#cba6f7"),
    palette!("rose pine", "#191724dd", "#e0def4", "#908caa", "#ebbcba"),
    palette!("tokyo night", "#1a1b26dd", "#c0caf5", "#565f89", "#7aa2f7"),
    palette!("gruvbox", "#282828dd", "#ebdbb2", "#a89984", "#fabd2f"),
    palette!("nord", "#2e3440dd", "#eceff4", "#9aa3b0", "#88c0d0"),
    palette!("everforest", "#2d353bdd", "#d3c6aa", "#859289", "#a7c080"),
    palette!("kanagawa", "#1f1f28dd", "#dcd7ba", "#727169", "#7e9cd8"),
    palette!("dracula", "#282a36dd", "#f8f8f2", "#6272a4", "#bd93f9"),
];

/// The gray default; deliberately not part of [`ALL`].
pub const GRAY: Named = palette!(
    "gray",
    "#1c1c1edd",
    "#f5f5f7",
    "#a1a1a6",
    super::DEFAULT_ACCENT
);

/// Look up a palette by name; unknown names are `None`.
pub fn get(name: &str) -> Option<Named> {
    if name.eq_ignore_ascii_case(DEFAULT_NAME) {
        return Some(GRAY);
    }
    ALL.iter()
        .find(|palette| palette.name.eq_ignore_ascii_case(name))
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::parse_color;

    #[test]
    fn every_palette_name_is_unique() {
        let mut names: Vec<&str> = ALL.iter().map(|palette| palette.name).collect();
        names.push(GRAY.name);
        let total = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), total);
    }

    #[test]
    fn every_palette_color_parses() {
        for palette in ALL.iter().chain(std::iter::once(&GRAY)) {
            for value in [
                palette.background,
                palette.foreground,
                palette.muted,
                palette.accent,
                palette.border,
            ] {
                assert!(
                    parse_color(value).is_some(),
                    "{} has an invalid color {value}",
                    palette.name
                );
            }
        }
    }

    #[test]
    fn lookup_ignores_case_and_falls_back_to_none() {
        assert_eq!(get("Navy").map(|palette| palette.name), Some("navy"));
        assert_eq!(get("gray").map(|palette| palette.name), Some("gray"));
        assert!(get("dynamic").is_none());
        assert!(get("nope").is_none());
    }
}
