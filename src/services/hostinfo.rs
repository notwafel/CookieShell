//! Host facts for the About tab: read once at startup, uptime refreshed.
//!
//! Every file is read through a path and every parser takes a string, so tests
//! never depend on the build machine's `/proc` or `/etc`.

use std::path::Path;
use std::time::Duration;

use futures::stream::{self, Stream};
use iced::Subscription;

use crate::app::Message;

mod updates;

const OS_RELEASE: &str = "/etc/os-release";
const PROC_UPTIME: &str = "/proc/uptime";
const PROC_HOSTNAME: &str = "/proc/sys/kernel/hostname";
const PROC_OSRELEASE: &str = "/proc/sys/kernel/osrelease";
const PROC_CPUINFO: &str = "/proc/cpuinfo";
const PROC_MEMINFO: &str = "/proc/meminfo";

/// Time between two uptime reads while the About tab is open.
pub const UPTIME_POLL: Duration = Duration::from_secs(30);

/// Time between two `checkupdates` runs.
pub const UPDATES_REFRESH: Duration = Duration::from_secs(6 * 60 * 60);

/// Deadline for the one `driftwm --version` probe at startup.
const PROBE_TIMEOUT: Duration = Duration::from_millis(500);

/// Everything the About tab shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostInfo {
    /// `PRETTY_NAME`, else `NAME`, else `"Linux"`.
    pub distro: String,
    /// `VERSION_ID`, else `VERSION`; empty when neither exists.
    pub version: String,
    /// `/proc/sys/kernel/osrelease`; empty when unreadable.
    pub kernel: String,
    /// `/proc/sys/kernel/hostname`; empty when unreadable.
    pub hostname: String,
    /// Whole seconds from `/proc/uptime`; `None` when unreadable.
    pub uptime_secs: Option<u64>,
    /// `$XDG_SESSION_TYPE`; empty when unset.
    pub session: String,
    /// First line of `driftwm --version`; `None` when it is not installed.
    pub driftwm: Option<String>,
    /// This crate's version.
    pub shell_version: String,
    /// Pending updates from `checkupdates`; `None` when unavailable.
    pub updates: Option<u32>,
    /// First `model name` from `/proc/cpuinfo`; empty when unreadable.
    pub cpu: String,
    /// `used / total` memory, e.g. `7.8 / 15.4 GiB`; empty when unreadable.
    pub memory: String,
}

/// Read every static fact once; only uptime and updates change later.
pub fn read() -> HostInfo {
    read_from(Path::new(OS_RELEASE), Path::new(PROC_UPTIME))
}

/// Same read with injected paths, so tests use a temp dir.
pub fn read_from(os_release: &Path, uptime: &Path) -> HostInfo {
    let (distro, version) = std::fs::read_to_string(os_release)
        .map(|text| parse_os_release(&text))
        .unwrap_or_else(|_| parse_os_release(""));
    HostInfo {
        distro,
        version,
        kernel: read_kernel(),
        hostname: read_hostname(),
        uptime_secs: read_uptime(uptime),
        session: std::env::var("XDG_SESSION_TYPE").unwrap_or_default(),
        driftwm: read_driftwm_version(),
        shell_version: env!("CARGO_PKG_VERSION").to_owned(),
        updates: None,
        cpu: read_cpu(),
        memory: read_memory(),
    }
}

/// `(distro, version)` from an `/etc/os-release` body.
///
/// `PRETTY_NAME` wins over `NAME`, `VERSION_ID` over `VERSION`; quotes are
/// stripped. A body without a name falls back to `"Linux"`.
pub fn parse_os_release(input: &str) -> (String, String) {
    let mut pretty = None;
    let mut name = None;
    let mut version_id = None;
    let mut version = None;
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = unquote(value.trim());
        match key.trim() {
            "PRETTY_NAME" => pretty = Some(value.to_owned()),
            "NAME" => name = Some(value.to_owned()),
            "VERSION_ID" => version_id = Some(value.to_owned()),
            "VERSION" => version = Some(value.to_owned()),
            _ => {}
        }
    }
    let non_empty = |value: Option<String>| value.filter(|value| !value.is_empty());
    let distro = non_empty(pretty)
        .or_else(|| non_empty(name))
        .unwrap_or_else(|| "Linux".to_owned());
    let version = non_empty(version_id)
        .or_else(|| non_empty(version))
        .unwrap_or_default();
    (distro, version)
}

/// Strip one pair of matching single or double quotes.
fn unquote(value: &str) -> &str {
    let bytes = value.as_bytes();
    if bytes.len() >= 2 {
        let quote = bytes[0];
        if (quote == b'"' || quote == b'\'') && bytes[bytes.len() - 1] == quote {
            return &value[1..value.len() - 1];
        }
    }
    value
}

/// Humanized uptime: `0m`, `1h 1m`, `1d 1h 1m`; seconds are dropped.
pub fn format_uptime(secs: u64) -> String {
    let days = secs / 86_400;
    let hours = secs % 86_400 / 3_600;
    let minutes = secs % 3_600 / 60;
    let mut parts = Vec::with_capacity(3);
    if days > 0 {
        parts.push(format!("{days}d"));
    }
    if hours > 0 {
        parts.push(format!("{hours}h"));
    }
    if minutes > 0 || parts.is_empty() {
        parts.push(format!("{minutes}m"));
    }
    parts.join(" ")
}

/// Whole seconds from the first field of `/proc/uptime`; 0 when unparsable.
pub fn parse_uptime(input: &str) -> u64 {
    input
        .split_whitespace()
        .next()
        .and_then(|field| field.parse::<f64>().ok())
        .filter(|secs| secs.is_finite() && *secs >= 0.0)
        .map_or(0, |secs| secs as u64)
}

/// Whole seconds from an uptime file; `None` when unreadable.
pub fn read_uptime(path: &Path) -> Option<u64> {
    std::fs::read_to_string(path)
        .ok()
        .map(|text| parse_uptime(&text))
}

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
fn read_cpu() -> String {
    std::fs::read_to_string(PROC_CPUINFO)
        .map(|text| parse_cpu(&text))
        .unwrap_or_default()
}

/// Memory usage; empty when `/proc/meminfo` is unreadable.
fn read_memory() -> String {
    std::fs::read_to_string(PROC_MEMINFO)
        .map(|text| parse_memory(&text))
        .unwrap_or_default()
}

/// Non-empty `checkupdates` output lines, one per pending package.
pub fn parse_checkupdates(input: &str) -> u32 {
    let lines = input.lines().filter(|line| !line.trim().is_empty()).count();
    u32::try_from(lines).unwrap_or(u32::MAX)
}

/// First non-empty output line, trimmed; `None` when the output is blank.
pub fn parse_tool_version(output: &str) -> Option<String> {
    output
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_owned)
}

/// Kernel release from `/proc`; empty when unreadable.
fn read_kernel() -> String {
    std::fs::read_to_string(PROC_OSRELEASE)
        .map(|release| release.trim().to_owned())
        .unwrap_or_default()
}

/// Kernel hostname, falling back to `$HOSTNAME`; empty when both are missing.
fn read_hostname() -> String {
    std::fs::read_to_string(PROC_HOSTNAME)
        .ok()
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .or_else(|| {
            std::env::var("HOSTNAME")
                .ok()
                .filter(|name| !name.is_empty())
        })
        .unwrap_or_default()
}

/// First line of `driftwm --version`; `None` when it is missing, fails or
/// misses the startup deadline.
///
/// shortcut: a timed-out probe thread is left to finish on its own; the child
/// is short-lived and its result is discarded.
fn read_driftwm_version() -> Option<String> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let version = std::process::Command::new("driftwm")
            .arg("--version")
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| parse_tool_version(&String::from_utf8_lossy(&output.stdout)));
        let _ = sender.send(version);
    });
    receiver.recv_timeout(PROBE_TIMEOUT).ok().flatten()
}

/// Uptime refreshes only while the About tab is open.
pub fn uptime_subscription() -> Subscription<Message> {
    Subscription::run_with(UptimeRequest, uptime_stream)
}

/// Subscription identity; nothing is configurable yet.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct UptimeRequest;

fn uptime_stream(_request: &UptimeRequest) -> impl Stream<Item = Message> + use<> {
    // First value is immediate; later ones are one poll apart.
    stream::unfold(true, |first| async move {
        if !first {
            tokio::time::sleep(UPTIME_POLL).await;
        }
        let secs = read_uptime(Path::new(PROC_UPTIME));
        Some((Message::HostUptime(secs), false))
    })
}

/// Run `checkupdates` at startup and then every [`UPDATES_REFRESH`].
pub fn updates_subscription() -> Subscription<Message> {
    updates::subscription()
}

#[cfg(test)]
mod tests;
