//! Clock and calendar helpers for the bar and the Today tab.

use chrono::{DateTime, Datelike, Local, Timelike};

/// Weekday/date and time for the bar: `("Fri · 11/12", "18:59")`.
pub fn bar_clock(now: &DateTime<Local>) -> (String, String) {
    const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let weekday = WEEKDAYS[now.weekday().num_days_from_monday() as usize];
    let date = format!("{weekday} · {:02}/{:02}", now.day(), now.month());
    let time = format!("{:02}:{:02}", now.hour(), now.minute());
    (date, time)
}

/// Monday-first month grid with exactly 42 entries; `None` pads the weeks.
pub fn month_grid(year: i32, month: u32) -> Vec<Option<u32>> {
    let Some(first) = chrono::NaiveDate::from_ymd_opt(year, month, 1) else {
        return vec![None; 42];
    };
    let offset = first.weekday().num_days_from_monday();
    let days = days_in_month(year, month);
    (0u32..42)
        .map(|cell| {
            let day = cell.checked_sub(offset)? + 1;
            (day <= days).then_some(day)
        })
        .collect()
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 0,
    }
}

fn is_leap(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// Fraction of the day elapsed, in `0.0..=1.0`.
pub fn progress_of_day(now: &DateTime<Local>) -> f32 {
    let seconds = now.hour() * 3600 + now.minute() * 60 + now.second();
    seconds as f32 / 86_400.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn bar_clock_formats_reference_style() {
        let dt = Local.with_ymd_and_hms(2026, 12, 11, 18, 59, 0).unwrap();
        assert_eq!(
            bar_clock(&dt),
            ("Fri · 11/12".to_string(), "18:59".to_string())
        );
    }

    #[test]
    fn month_grid_starts_on_monday() {
        let g = month_grid(2026, 12);
        assert_eq!(g.len(), 42);
        assert_eq!(g[0], None); // Mon 30 Nov
        assert_eq!(g[1], Some(1)); // Tue 1 Dec 2026
        assert_eq!(g[31], Some(31));
    }

    #[test]
    fn month_grid_handles_leap_february_and_bad_months() {
        let leap = month_grid(2028, 2);
        assert!(leap.contains(&Some(29)));
        assert!(!leap.contains(&Some(30)));
        assert!(!month_grid(2026, 2).contains(&Some(29)));
        assert_eq!(month_grid(2026, 13), vec![None; 42]);
    }

    #[test]
    fn progress_of_day_is_a_fraction() {
        let noon = Local.with_ymd_and_hms(2026, 12, 11, 12, 0, 0).unwrap();
        assert!((progress_of_day(&noon) - 0.5).abs() < 0.001);
    }
}
