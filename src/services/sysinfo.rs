//! Local system facts: CPU, memory, disk and temperature.
//!
//! Every source is read through a path or a string so tests never touch the
//! build machine's `/proc`.

use std::path::Path;
use std::time::Duration;

use futures::stream::{self, Stream};
use iced::Subscription;

use crate::app::Message;
use crate::services::ServiceState;

mod disk;
pub use disk::read_disk;

/// Time between two polls while the System tab is open.
pub const POLL: Duration = Duration::from_secs(2);

const PROC_ROOT: &str = "/proc";
const THERMAL_ROOT: &str = "/sys/class/thermal";

/// One CPU counter sample, split the way `cpu_percent` needs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuTimes {
    /// user + nice + system + irq + softirq + steal.
    pub busy: u64,
    /// idle + iowait.
    pub idle: u64,
}

/// Everything the System tab shows, in one poll.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    /// Busy share since the previous sample, 0–100.
    pub cpu: f32,
    /// Used memory in KiB.
    pub mem_used: u64,
    /// Total memory in KiB; 0 when `/proc/meminfo` was unreadable.
    pub mem_total: u64,
    /// Used disk share, 0.0–1.0.
    pub disk_used: f32,
    /// Root filesystem size in bytes; 0 when `df` failed.
    pub disk_total: u64,
    /// First readable thermal zone in degrees Celsius.
    pub temp_c: Option<f32>,
}

/// Raw reading of every source before the CPU delta is computed.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub cpu: Option<CpuTimes>,
    pub mem: Option<(u64, u64)>,
    /// `(total, used)` in bytes from `df`.
    pub disk: Option<(u64, u64)>,
    pub temp_c: Option<f32>,
}

impl Reading {
    /// Snapshot with `prev` as the CPU baseline; `None` without CPU or memory.
    pub fn snapshot(&self, prev: Option<CpuTimes>) -> Option<Snapshot> {
        let cpu_times = self.cpu?;
        let (mem_used, mem_total) = self.mem?;
        let cpu = prev.map_or(0.0, |prev| cpu_percent(prev, cpu_times));
        let (disk_used, disk_total) = disk_values(self.disk).unwrap_or((0.0, 0));
        Some(Snapshot {
            cpu,
            mem_used,
            mem_total,
            disk_used,
            disk_total,
            temp_c: self.temp_c,
        })
    }

    /// Keep the last CPU and memory values, apply any fresh disk and temperature.
    ///
    /// Used when `/proc` hiccups: a transient CPU or meminfo failure must not
    /// flash the whole tab to `Unavailable`.
    pub fn refresh(&self, last: &Snapshot) -> Snapshot {
        let (disk_used, disk_total) =
            disk_values(self.disk).unwrap_or((last.disk_used, last.disk_total));
        Snapshot {
            cpu: last.cpu,
            mem_used: last.mem_used,
            mem_total: last.mem_total,
            disk_used,
            disk_total,
            temp_c: self.temp_c.or(last.temp_c),
        }
    }
}

/// Disk `(used fraction, total bytes)`; `None` without a usable total.
fn disk_values(disk: Option<(u64, u64)>) -> Option<(f32, u64)> {
    match disk {
        Some((total, used)) if total > 0 => {
            Some(((used as f32 / total as f32).clamp(0.0, 1.0), total))
        }
        _ => None,
    }
}

/// Parse the first `cpu` line of `/proc/stat`.
pub fn parse_cpu_times(input: &str) -> Option<CpuTimes> {
    let mut fields = input.lines().next()?.split_whitespace();
    if fields.next()? != "cpu" {
        return None;
    }
    let mut values = [0u64; 10];
    for (slot, field) in values.iter_mut().zip(fields) {
        *slot = field.parse().ok()?;
    }
    Some(CpuTimes {
        busy: values[0] + values[1] + values[2] + values[5] + values[6] + values[7],
        idle: values[3] + values[4],
    })
}

/// Busy share between two samples, 0–100.
pub fn cpu_percent(prev: CpuTimes, cur: CpuTimes) -> f32 {
    let busy = cur.busy.saturating_sub(prev.busy);
    let idle = cur.idle.saturating_sub(prev.idle);
    let total = busy + idle;
    if total == 0 {
        0.0
    } else {
        (busy as f32 * 100.0 / total as f32).clamp(0.0, 100.0)
    }
}

/// Parse `MemTotal` and `MemAvailable` into `(used, total)` KiB.
pub fn parse_meminfo(input: &str) -> Option<(u64, u64)> {
    let mut total = None;
    let mut available = None;
    for line in input.lines() {
        let Some((key, rest)) = line.split_once(':') else {
            continue;
        };
        let Some(value) = rest
            .split_whitespace()
            .next()
            .and_then(|value| value.parse::<u64>().ok())
        else {
            continue;
        };
        match key {
            "MemTotal" => total = Some(value),
            "MemAvailable" => available = Some(value),
            _ => {}
        }
    }
    let total = total?;
    Some((total.saturating_sub(available?), total))
}

/// Parse a thermal zone's millidegrees into Celsius.
pub fn parse_temp_millideg(input: &str) -> Option<f32> {
    let millideg = input.trim().parse::<f32>().ok()?;
    millideg.is_finite().then_some(millideg / 1000.0)
}

/// Parse the second line of `LC_ALL=C df -P -B1 /` into `(total, used)` bytes.
pub fn parse_df(input: &str) -> Option<(u64, u64)> {
    let mut fields = input.lines().nth(1)?.split_whitespace();
    let _filesystem = fields.next()?;
    let total = fields.next()?.parse().ok()?;
    let used = fields.next()?.parse().ok()?;
    Some((total, used))
}

/// First readable thermal zone under `root`, in Celsius.
pub fn read_temp(root: &Path) -> Option<f32> {
    std::fs::read_dir(root)
        .ok()?
        .flatten()
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("thermal_zone")
        })
        .find_map(|entry| std::fs::read_to_string(entry.path().join("temp")).ok())
        .and_then(|text| parse_temp_millideg(&text))
}

/// Read `/proc/stat`, `/proc/meminfo`, the first thermal zone and `disk`.
pub fn read(proc_root: &Path, thermal_root: &Path, disk: Option<(u64, u64)>) -> Reading {
    Reading {
        cpu: std::fs::read_to_string(proc_root.join("stat"))
            .ok()
            .and_then(|text| parse_cpu_times(&text)),
        mem: std::fs::read_to_string(proc_root.join("meminfo"))
            .ok()
            .and_then(|text| parse_meminfo(&text)),
        disk,
        temp_c: read_temp(thermal_root),
    }
}

/// Poll only while the System tab is open; the key restarts the stream cleanly.
pub fn subscription() -> Subscription<Message> {
    Subscription::run_with(Request, stream)
}

/// Subscription identity; there is nothing configurable yet.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct Request;

/// Stream state: the first pass primes the CPU baseline and keeps the last
/// good snapshot so a transient `/proc` failure does not blank the tab.
#[derive(Debug, Default)]
struct State {
    primed: bool,
    prev: Option<CpuTimes>,
    last: Option<Snapshot>,
    df_warned: bool,
}

fn stream(_request: &Request) -> impl Stream<Item = Message> + use<> {
    let proc = Path::new(PROC_ROOT);
    let thermal = Path::new(THERMAL_ROOT);
    stream::unfold(State::default(), move |mut state| async move {
        if !state.primed {
            state.prev = read(proc, thermal, None).cpu;
            state.primed = true;
        }
        tokio::time::sleep(POLL).await;

        let (disk, df_warned) = disk::read_disk_async(state.df_warned).await;
        state.df_warned = df_warned;
        let reading = read(proc, thermal, disk);
        let next = reading.cpu;

        // A missing CPU baseline means no delta yet; keep the last snapshot and
        // refresh only the sources that did answer.
        let fresh = state.prev.and_then(|prev| reading.snapshot(Some(prev)));
        let message = if let Some(snapshot) = fresh {
            state.last = Some(snapshot.clone());
            Message::Sys(ServiceState::Ready(snapshot))
        } else if let Some(last) = state.last.take() {
            let refreshed = reading.refresh(&last);
            state.last = Some(refreshed.clone());
            Message::Sys(ServiceState::Ready(refreshed))
        } else {
            Message::Sys(ServiceState::Unavailable("cannot read system data"))
        };

        state.prev = next;
        Some((message, state))
    })
}

#[cfg(test)]
mod tests;
