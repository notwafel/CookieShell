//! Installed font families from `fc-list`, cached once per process.

use std::sync::OnceLock;
use std::time::Duration;

use cookieshell::util::spawn::run_with_timeout_for;

/// Deadline for the probe; a hung `fc-list` must not stall the UI.
const TIMEOUT: Duration = Duration::from_secs(2);
/// Families offered when `fc-list` is missing.
const DEFAULTS: [&str; 2] = ["Inter", "JetBrainsMono Nerd Font"];
/// Name fragments that mark a rounded family.
const ROUNDED: [&str; 4] = ["rounded", "soft", "comfortaa", "quicksand"];

/// Families plus whether they are the fallback.
#[derive(Debug, Clone)]
pub struct Catalog {
    pub families: Vec<String>,
    pub fallback: bool,
}

static CATALOG: OnceLock<Catalog> = OnceLock::new();

/// Parse `fc-list` output: trim, drop empty lines, dedupe case-insensitively
/// (first spelling wins), sort alphabetically.
pub fn parse_families(text: &str) -> Vec<String> {
    let mut families: Vec<String> = Vec::new();
    for line in text.lines() {
        let family = line.trim();
        if family.is_empty() {
            continue;
        }
        if families
            .iter()
            .any(|known| known.eq_ignore_ascii_case(family))
        {
            continue;
        }
        families.push(family.to_owned());
    }
    families.sort_by_key(|family| family.to_lowercase());
    families
}

/// Defaults plus the current picks, for a machine without `fc-list`.
pub fn fallback_families(current: &[String]) -> Vec<String> {
    let mut lines = DEFAULTS.join("\n");
    for family in current {
        lines.push('\n');
        lines.push_str(family);
    }
    parse_families(&lines)
}

/// First family whose name marks it as rounded.
pub fn rounded_family(families: &[String]) -> Option<&str> {
    families.iter().map(String::as_str).find(|family| {
        let family = family.to_lowercase();
        ROUNDED.iter().any(|word| family.contains(word))
    })
}

/// The catalog, once [`catalog`] has finished.
pub fn cached() -> Option<&'static Catalog> {
    CATALOG.get()
}

/// Load the families once per process; `current` seeds the fallback.
pub async fn catalog(current: Vec<String>) -> &'static Catalog {
    if let Some(catalog) = CATALOG.get() {
        return catalog;
    }
    let loaded =
        match run_with_timeout_for("fc-list", &["--format", "%{family[0]}\n"], TIMEOUT).await {
            Ok(text) => {
                let families = parse_families(&text);
                if families.is_empty() {
                    Catalog {
                        families: fallback_families(&current),
                        fallback: true,
                    }
                } else {
                    Catalog {
                        families,
                        fallback: false,
                    }
                }
            }
            Err(_) => Catalog {
                families: fallback_families(&current),
                fallback: true,
            },
        };
    CATALOG.get_or_init(|| loaded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_trimmed_sorted_unique_families() {
        let input = "  Inter \nArial\n\ninter\nJetBrainsMono Nerd Font\nArial\n";
        assert_eq!(
            parse_families(input),
            vec!["Arial", "Inter", "JetBrainsMono Nerd Font"]
        );
    }

    #[test]
    fn empty_output_parses_to_nothing() {
        assert!(parse_families("  \n\n").is_empty());
    }

    #[test]
    fn fallback_always_contains_inter() {
        let families = fallback_families(&[]);
        assert!(families.iter().any(|family| family == "Inter"));
        assert!(
            families
                .iter()
                .any(|family| family == "JetBrainsMono Nerd Font")
        );
    }

    #[test]
    fn fallback_keeps_the_current_picks() {
        let families = fallback_families(&["Fira Sans".to_owned()]);
        assert!(families.iter().any(|family| family == "Fira Sans"));
    }

    #[test]
    fn rounded_family_takes_the_first_match() {
        let families = [
            "Arial".to_owned(),
            "Baloo Soft".to_owned(),
            "Quicksand".to_owned(),
        ];
        assert_eq!(rounded_family(&families), Some("Baloo Soft"));
    }

    #[test]
    fn rounded_family_is_none_without_a_rounded_face() {
        assert_eq!(rounded_family(&["Arial".to_owned()]), None);
    }
}
