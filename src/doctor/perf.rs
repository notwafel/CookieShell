//! `doctor --perf`: idle RSS and CPU time from `/proc`.
//!
//! GPU is not measured: there is no portable counter, so the README points at
//! `nvtop` / `radeontop` for that budget.

use std::time::Duration;

/// Sampling window for the CPU delta.
const WINDOW: Duration = Duration::from_secs(5);
/// USER_HZ assumed when converting ticks; the usual Linux value.
const TICKS_PER_SEC: f64 = 100.0;

/// Print the two perf lines; missing fields print `unavailable` and never fail
/// the command.
pub fn run() {
    match rss() {
        Some(kb) => println!("{:<4} {:<16} {kb} kB", "perf", "rss"),
        None => println!("{:<4} {:<16} unavailable", "perf", "rss"),
    }
    let before = cpu_ticks();
    std::thread::sleep(WINDOW);
    match (before, cpu_ticks()) {
        (Some(before), Some(after)) => {
            let ticks = after.saturating_sub(before);
            let secs = ticks as f64 / TICKS_PER_SEC;
            let percent = secs / WINDOW.as_secs_f64() * 100.0;
            println!(
                "{:<4} {:<16} {ticks} ticks in 5 s ({secs:.2} s, {percent:.1}%)",
                "perf", "cpu"
            );
        }
        _ => println!("{:<4} {:<16} unavailable", "perf", "cpu"),
    }
}

fn rss() -> Option<u64> {
    let text = std::fs::read_to_string("/proc/self/status").ok()?;
    parse_vm_rss(&text)
}

fn cpu_ticks() -> Option<u64> {
    let text = std::fs::read_to_string("/proc/self/stat").ok()?;
    parse_cpu_ticks(&text)
}

/// `VmRSS` in kB from a `/proc/self/status` body.
pub fn parse_vm_rss(text: &str) -> Option<u64> {
    text.lines()
        .find_map(|line| line.strip_prefix("VmRSS:"))
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|value| value.parse().ok())
}

/// `utime + stime` in clock ticks from a `/proc/self/stat` line.
///
/// The command name in field 2 may contain spaces, so parsing starts after
/// its closing parenthesis; `utime` is then the 12th field.
pub fn parse_cpu_ticks(text: &str) -> Option<u64> {
    let rest = text.rsplit_once(')')?.1;
    let mut fields = rest.split_whitespace();
    let utime = fields.nth(11)?.parse::<u64>().ok()?;
    let stime = fields.next()?.parse::<u64>().ok()?;
    Some(utime + stime)
}
