//! Root filesystem usage from `df` for the sysinfo stream.

use std::process::Stdio;
use std::time::Duration;

use super::parse_df;

/// A `df` slower than this is treated as a failure.
const TIMEOUT: Duration = Duration::from_secs(2);

/// Async disk read for the stream: no blocking worker, killed on timeout.
///
/// `warned` keeps the failure log to once per stream instead of every poll.
pub(super) async fn read_disk_async(warned: bool) -> (Option<(u64, u64)>, bool) {
    read_disk_command("df", warned).await
}

pub(super) async fn read_disk_command(program: &str, warned: bool) -> (Option<(u64, u64)>, bool) {
    let output = tokio::process::Command::new(program)
        .args(["-P", "-B1", "/"])
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .output();
    match tokio::time::timeout(TIMEOUT, output).await {
        Ok(Ok(output)) if output.status.success() => {
            (parse_df(&String::from_utf8_lossy(&output.stdout)), warned)
        }
        Ok(Ok(output)) => {
            if !warned {
                tracing::warn!(status = %output.status, "df failed; disk reading skipped");
            }
            (None, true)
        }
        Ok(Err(error)) => {
            if !warned {
                tracing::warn!(%error, "df unavailable; disk reading skipped");
            }
            (None, true)
        }
        Err(_) => {
            if !warned {
                tracing::warn!("df timed out; disk reading skipped");
            }
            (None, true)
        }
    }
}
