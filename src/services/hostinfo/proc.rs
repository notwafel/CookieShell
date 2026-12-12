//! `/proc` readers for the terminal preview: CPU model and memory usage.

const PROC_CPUINFO: &str = "/proc/cpuinfo";
const PROC_MEMINFO: &str = "/proc/meminfo";

/// First CPU model name from a `/proc/cpuinfo` body; empty when absent.
pub fn parse_cpu(input: &str) -> String {
    input
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(key, _)| key.trim() == "model name")
        .map(|(_, value)| value.trim().to_owned())
        .unwrap_or_default()
}

/// `used / total` memory from a `/proc/meminfo` body; empty when incomplete.
///
/// Used is `MemTotal - MemAvailable`, so caches count as free, matching what
/// Fastfetch reports.
pub fn parse_memory(input: &str) -> String {
    let field = |name: &str| {
        input
            .lines()
            .filter_map(|line| line.split_once(':'))
            .find(|(key, _)| key.trim() == name)
            .and_then(|(_, value)| value.split_whitespace().next())
            .and_then(|value| value.parse::<u64>().ok())
    };
    let (Some(total), Some(available)) = (field("MemTotal"), field("MemAvailable")) else {
        return String::new();
    };
    let used = total.saturating_sub(available);
    format!(
        "{:.1} / {:.1} GiB",
        used as f64 / 1_048_576.0,
        total as f64 / 1_048_576.0
    )
}

/// First CPU model name; empty when `/proc/cpuinfo` is unreadable.
pub(crate) fn read_cpu() -> String {
    std::fs::read_to_string(PROC_CPUINFO)
        .map(|text| parse_cpu(&text))
        .unwrap_or_default()
}

/// Memory usage; empty when `/proc/meminfo` is unreadable.
pub(crate) fn read_memory() -> String {
    std::fs::read_to_string(PROC_MEMINFO)
        .map(|text| parse_memory(&text))
        .unwrap_or_default()
}
