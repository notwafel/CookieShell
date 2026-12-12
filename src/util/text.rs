//! Text truncation and duration formatting.

use std::borrow::Cow;

/// Truncate to at most `n` characters, ending in ` …` when it truncates.
///
/// Counts characters, never bytes, so multi-byte text is never split. At
/// degenerate widths the ellipsis is the only suffix: `n == 1` yields `"…"`
/// and `n == 2` yields `" …"`.
pub fn truncate_at_chars(text: &str, n: usize) -> Cow<'_, str> {
    if text.chars().count() <= n {
        return Cow::Borrowed(text);
    }
    if n == 0 {
        return Cow::Owned(String::new());
    }
    if n == 1 {
        return Cow::Owned("…".to_owned());
    }
    let mut out = String::with_capacity(n);
    out.extend(text.chars().take(n - 2));
    out.push_str(" …");
    Cow::Owned(out)
}

/// Format seconds as `minutes:seconds` (`185` -> `"3:05"`).
pub fn human_duration(seconds: u64) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncate_respects_char_boundaries() {
        assert_eq!(truncate_at_chars("naïve naïve", 6), "naïv …");
        assert_eq!(truncate_at_chars("short", 40), "short");
        assert_eq!(truncate_at_chars("", 5), "");
    }

    #[test]
    fn human_duration_formats_minutes() {
        assert_eq!(human_duration(0), "0:00");
        assert_eq!(human_duration(185), "3:05");
    }

    #[test]
    fn truncate_handles_tiny_widths() {
        assert_eq!(truncate_at_chars("abc", 0), "");
        assert_eq!(truncate_at_chars("abc", 1), "…");
        assert_eq!(truncate_at_chars("abc", 2), " …");
    }
}
