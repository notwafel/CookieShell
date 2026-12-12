//! `cookieshell doctor`: a checklist of the shell's runtime dependencies.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use crate::config::ConfigError;

mod perf;

/// A probe must answer within this window.
const PROBE_TIMEOUT: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Ok,
    Warn,
    Fail,
}

impl Status {
    fn label(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Warn => "warn",
            Self::Fail => "fail",
        }
    }
}

struct Check {
    name: &'static str,
    status: Status,
    detail: String,
}

/// Print the checklist; exit 1 when any check fails.
///
/// `perf` adds the RSS and CPU lines and never changes the exit code.
pub fn run(perf: bool) -> ExitCode {
    let checks = checks();
    for check in &checks {
        println!(
            "{:<4} {:<16} {}",
            check.status.label(),
            check.name,
            check.detail
        );
    }
    if perf {
        self::perf::run();
    }
    if checks.iter().any(|check| check.status == Status::Fail) {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn checks() -> Vec<Check> {
    vec![
        runtime_dir(),
        driftwm_socket(),
        driftwm_state(),
        config(),
        blur(),
        command("wpctl"),
        command("checkupdates"),
    ]
}

fn runtime_dir() -> Check {
    let Some(dir) = std::env::var_os("XDG_RUNTIME_DIR").filter(|value| !value.is_empty()) else {
        return Check {
            name: "runtime dir",
            status: Status::Fail,
            detail: "$XDG_RUNTIME_DIR is not set; the IPC socket cannot be created".to_owned(),
        };
    };
    let probe = Path::new(&dir).join(format!(".cookieshell-doctor-{}", std::process::id()));
    match std::fs::write(&probe, b"") {
        Ok(()) => {
            let _ = std::fs::remove_file(&probe);
            Check {
                name: "runtime dir",
                status: Status::Ok,
                detail: format!("{} is writable", Path::new(&dir).display()),
            }
        }
        Err(error) => Check {
            name: "runtime dir",
            status: Status::Fail,
            detail: format!("{} is not writable: {error}", Path::new(&dir).display()),
        },
    }
}

fn driftwm_socket() -> Check {
    match crate::ipc::client::socket_path() {
        Some(path) if path.exists() => Check {
            name: "driftwm socket",
            status: Status::Ok,
            detail: path.display().to_string(),
        },
        Some(path) => Check {
            name: "driftwm socket",
            status: Status::Warn,
            detail: format!(
                "{} not found; desktop switching and the feed stay offline",
                path.display()
            ),
        },
        None => Check {
            name: "driftwm socket",
            status: Status::Warn,
            detail: "WAYLAND_DISPLAY or XDG_RUNTIME_DIR is not set".to_owned(),
        },
    }
}

fn driftwm_state() -> Check {
    let Some(path) = crate::ipc::client::socket_path().filter(|path| path.exists()) else {
        return Check {
            name: "driftwm state",
            status: Status::Warn,
            detail: "not checked: no driftwm socket".to_owned(),
        };
    };
    match probe_state(&path) {
        Ok(()) => Check {
            name: "driftwm state",
            status: Status::Ok,
            detail: "state reply parsed".to_owned(),
        },
        Err(error) => Check {
            name: "driftwm state",
            status: Status::Warn,
            detail: error,
        },
    }
}

fn probe_state(path: &Path) -> Result<(), String> {
    let mut stream = std::os::unix::net::UnixStream::connect(path).map_err(|e| e.to_string())?;
    stream
        .set_read_timeout(Some(PROBE_TIMEOUT))
        .map_err(|e| e.to_string())?;
    stream
        .set_write_timeout(Some(PROBE_TIMEOUT))
        .map_err(|e| e.to_string())?;
    stream
        .write_all(b"\"State\"\n")
        .map_err(|e| e.to_string())?;
    let mut line = String::new();
    BufReader::new(stream)
        .read_line(&mut line)
        .map_err(|e| e.to_string())?;
    if crate::ipc::subscribe::parse_event(&line).is_some() {
        Ok(())
    } else {
        Err("state reply did not parse as a driftwm snapshot".to_owned())
    }
}

fn config() -> Check {
    let path = crate::config::path();
    match crate::config::load(&path) {
        Ok((_, warnings)) if warnings.is_empty() => Check {
            name: "config",
            status: Status::Ok,
            detail: format!("{} parsed", path.display()),
        },
        Ok((_, warnings)) => Check {
            name: "config",
            status: Status::Warn,
            detail: format!(
                "{} parsed with {} warning(s): {}",
                path.display(),
                warnings.len(),
                warnings.join("; ")
            ),
        },
        Err(ConfigError::Read { source, .. }) if source.kind() == std::io::ErrorKind::NotFound => {
            Check {
                name: "config",
                status: Status::Warn,
                detail: format!("{} missing; defaults will be used", path.display()),
            }
        }
        Err(error) => Check {
            name: "config",
            status: Status::Fail,
            detail: error.to_string(),
        },
    }
}

fn blur() -> Check {
    let path = driftwm_config_path();
    let rule = path
        .as_deref()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .is_some_and(|text| blur_rule_present(&text));
    if rule {
        let path = path.map_or_else(|| "driftwm config".to_owned(), |p| p.display().to_string());
        return Check {
            name: "blur",
            status: Status::Ok,
            detail: format!("window rule with blur = true in {path}"),
        };
    }
    let suffix = path.map_or_else(
        || "driftwm config path unknown".to_owned(),
        |path| format!("no blur rule in {}", path.display()),
    );
    Check {
        name: "blur",
        status: Status::Warn,
        detail: format!(
            "client-side blur requested via ext-background-effect-v1; \
             compositor support not probed ({suffix})"
        ),
    }
}

/// `$XDG_CONFIG_HOME/driftwm/config.toml`, else `$HOME/.config/driftwm/config.toml`.
fn driftwm_config_path() -> Option<PathBuf> {
    driftwm_config_path_from(
        std::env::var_os("XDG_CONFIG_HOME").as_deref(),
        std::env::var_os("HOME").as_deref(),
    )
}

fn driftwm_config_path_from(
    xdg: Option<&std::ffi::OsStr>,
    home: Option<&std::ffi::OsStr>,
) -> Option<PathBuf> {
    let base = xdg
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            home.filter(|value| !value.is_empty())
                .map(|home| PathBuf::from(home).join(".config"))
        })?;
    Some(base.join("driftwm").join("config.toml"))
}

/// Whether the driftwm config has any window rule with `blur = true`.
fn blur_rule_present(text: &str) -> bool {
    let Ok(value) = toml::from_str::<toml::Value>(text) else {
        return false;
    };
    value
        .get("window_rules")
        .and_then(toml::Value::as_array)
        .is_some_and(|rules| {
            rules
                .iter()
                .any(|rule| rule.get("blur").and_then(toml::Value::as_bool) == Some(true))
        })
}

fn command(name: &'static str) -> Check {
    match find_command(name) {
        Some(path) => Check {
            name,
            status: Status::Ok,
            detail: path.display().to_string(),
        },
        None => Check {
            name,
            status: Status::Warn,
            detail: "not found; its module stays unavailable".to_owned(),
        },
    }
}

fn find_command(name: &str) -> Option<PathBuf> {
    let paths = std::env::var_os("PATH")?;
    std::env::split_paths(&paths)
        .map(|dir| dir.join(name))
        .find(|candidate| is_executable(candidate))
}

/// A regular file with at least one executable bit set.
fn is_executable(path: &Path) -> bool {
    path.metadata()
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

#[cfg(test)]
#[path = "doctor/tests.rs"]
mod tests;
