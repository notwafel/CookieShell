//! LRC parsing and active-line selection.

/// One timed lyric line.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LrcLine {
    pub at_ms: u64,
    pub text: String,
}

/// Parse LRC text into lines sorted by timestamp.
///
/// Every `[mm:ss]`, `[mm:ss.x]`, `[mm:ss.xx]` and `[mm:ss.xxx]` stamp on a
/// line produces its own entry; other bracket tags are metadata and ignored.
/// Lines without text or without a stamp are dropped, and `[offset:]` never
/// affects the result: the configured offset is the single source of truth.
pub fn parse_lrc(src: &str) -> Vec<LrcLine> {
    let mut lines = Vec::new();
    for raw in src.lines() {
        let mut rest = raw.trim_start();
        let mut stamps = Vec::new();
        while let Some(after_open) = rest.strip_prefix('[') {
            let Some(close) = after_open.find(']') else {
                break;
            };
            if let Some(at_ms) = parse_stamp(&after_open[..close]) {
                stamps.push(at_ms);
            }
            rest = after_open[close + 1..].trim_start();
        }
        let text = rest.trim();
        if stamps.is_empty() || text.is_empty() {
            continue;
        }
        for at_ms in stamps {
            lines.push(LrcLine {
                at_ms,
                text: text.to_owned(),
            });
        }
    }
    lines.sort_by_key(|line| line.at_ms);
    lines
}

/// Index of the line playing at `position_ms`, shifted by `offset_ms`.
///
/// A positive offset delays the lyrics, a negative one advances them; before
/// the first line there is no active index.
pub fn active_index(lines: &[LrcLine], position_ms: u64, offset_ms: i64) -> Option<usize> {
    // Same as `saturating_sub_signed`, which needs a newer MSRV.
    let position = if offset_ms >= 0 {
        position_ms.saturating_sub(offset_ms as u64)
    } else {
        position_ms.saturating_add(offset_ms.unsigned_abs())
    };
    let after = lines.partition_point(|line| line.at_ms <= position);
    (after > 0).then(|| after - 1)
}

/// Milliseconds for one `mm:ss` or `mm:ss.fff` stamp body.
fn parse_stamp(tag: &str) -> Option<u64> {
    let (minutes, rest) = tag.split_once(':')?;
    if minutes.is_empty() || minutes.len() > 3 || !minutes.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (seconds, fraction) = match rest.split_once('.') {
        Some((seconds, fraction)) => (seconds, Some(fraction)),
        None => (rest, None),
    };
    if seconds.len() != 2 || !seconds.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let seconds: u64 = seconds.parse().ok()?;
    if seconds >= 60 {
        return None;
    }
    let fraction_ms = match fraction {
        None => 0,
        Some(fraction)
            if !fraction.is_empty()
                && fraction.len() <= 3
                && fraction.bytes().all(|b| b.is_ascii_digit()) =>
        {
            let value: u64 = fraction.parse().ok()?;
            match fraction.len() {
                1 => value * 100,
                2 => value * 10,
                _ => value,
            }
        }
        Some(_) => return None,
    };
    let minutes: u64 = minutes.parse().ok()?;
    minutes
        .checked_mul(60_000)?
        .checked_add(seconds * 1_000)?
        .checked_add(fraction_ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multiple_timestamps_per_line() {
        let src = "[00:12.50][00:40.00]chorus\n[00:01.00]intro\n";
        let lines = parse_lrc(src);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].at_ms, 1_000);
        assert_eq!(lines[1].at_ms, 12_500);
        assert_eq!(lines[2].at_ms, 40_000);
        assert_eq!(lines[1].text, "chorus");
    }

    #[test]
    fn accepts_every_fraction_width() {
        let lines = parse_lrc("[00:01]a\n[00:02.5]b\n[00:03.25]c\n[00:04.125]d\n");
        let stamps: Vec<u64> = lines.iter().map(|line| line.at_ms).collect();
        assert_eq!(stamps, vec![1_000, 2_500, 3_250, 4_125]);
    }

    #[test]
    fn pads_short_fractions() {
        let lines = parse_lrc("[00:01.05]a\n[00:02.005]b\n");
        let stamps: Vec<u64> = lines.iter().map(|line| line.at_ms).collect();
        assert_eq!(stamps, vec![1_050, 2_005]);
    }

    #[test]
    fn accepts_three_digit_minutes() {
        let lines = parse_lrc("[100:00]long\n[999:59.999]longer\n");
        let stamps: Vec<u64> = lines.iter().map(|line| line.at_ms).collect();
        assert_eq!(stamps, vec![6_000_000, 59_999_999]);
    }

    #[test]
    fn blank_lines_between_stamps_are_ignored() {
        let lines = parse_lrc("\n\n[00:01.00]one\n\n[00:02.00]two\n\n");
        assert_eq!(lines.len(), 2);
    }

    #[test]
    fn text_may_contain_brackets_after_the_stamps() {
        let lines = parse_lrc("[00:01.00]hello [world]\n[00:02.00][not-a-stamp]kept\n");
        assert_eq!(lines[0].text, "hello [world]");
        assert_eq!(lines[1].text, "kept");
    }

    #[test]
    fn drops_metadata_tags() {
        let src = "[ar:Artist]\n[ti:Title]\n[offset:+500]\n[00:01.00]first\n";
        let lines = parse_lrc(src);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text, "first");
    }

    #[test]
    fn sorts_unsorted_input_stably() {
        let src = "[00:10.00]late\n[00:01.00]early\n[00:10.00]late again\n";
        let lines = parse_lrc(src);
        let texts: Vec<&str> = lines.iter().map(|line| line.text.as_str()).collect();
        assert_eq!(texts, vec!["early", "late", "late again"]);
    }

    #[test]
    fn trims_text_and_handles_crlf() {
        let lines = parse_lrc("[00:01.00]  spaced  \r\n[00:02.00]next\r\n");
        assert_eq!(lines[0].text, "spaced");
        assert_eq!(lines[1].text, "next");
    }

    #[test]
    fn empty_input_and_garbage_are_total() {
        assert!(parse_lrc("").is_empty());
        assert!(parse_lrc("no timestamps here").is_empty());
        assert!(parse_lrc("[99:99.999]bad").is_empty());
        assert!(parse_lrc("[-1:00]bad").is_empty());
        assert!(parse_lrc("[00:60]bad").is_empty());
        assert!(parse_lrc("[00:01.1234]bad").is_empty());
        assert!(parse_lrc("[00:01.00]").is_empty());
    }

    #[test]
    fn active_index_respects_offset() {
        let lines = vec![
            LrcLine {
                at_ms: 1_000,
                text: "a".to_owned(),
            },
            LrcLine {
                at_ms: 2_000,
                text: "b".to_owned(),
            },
        ];
        assert_eq!(active_index(&lines, 900, 0), None);
        assert_eq!(active_index(&lines, 1_000, 0), Some(0));
        assert_eq!(active_index(&lines, 1_000, 200), None);
        assert_eq!(active_index(&lines, 2_000, -200), Some(1));
        assert_eq!(active_index(&[], 5_000, 0), None);
    }

    #[test]
    fn active_index_saturates_under_a_large_offset() {
        let lines = vec![LrcLine {
            at_ms: 0,
            text: "a".to_owned(),
        }];
        // Saturating subtraction floors at zero, so the first line stays active.
        assert_eq!(active_index(&lines, 0, i64::MAX), Some(0));
        assert_eq!(active_index(&lines, 0, i64::MIN), Some(0));
        assert_eq!(active_index(&lines, 1, i64::MAX), Some(0));
    }
}
