use super::updates::{Check, check_updates};
use super::*;

#[test]
fn os_release_prefers_pretty_name() {
    let s = "NAME=\"Arch Linux\"\nPRETTY_NAME=\"Arch Linux\"\nVERSION_ID=rolling\n";
    assert_eq!(
        parse_os_release(s),
        ("Arch Linux".to_owned(), "rolling".to_owned())
    );
}

#[test]
fn os_release_falls_back_and_strips_quotes() {
    let s = "NAME=\"Debian GNU/Linux\"\nVERSION=\"12 (bookworm)\"\n";
    assert_eq!(
        parse_os_release(s),
        ("Debian GNU/Linux".to_owned(), "12 (bookworm)".to_owned())
    );
    let s = "NAME=Fedora\nVERSION=\"39 (Workstation)\"\nVERSION_ID=39\n";
    assert_eq!(parse_os_release(s), ("Fedora".to_owned(), "39".to_owned()));
}

#[test]
fn os_release_without_name_is_linux() {
    assert_eq!(parse_os_release(""), ("Linux".to_owned(), String::new()));
    assert_eq!(
        parse_os_release("# comment\ngarbage\n"),
        ("Linux".to_owned(), String::new())
    );
    assert_eq!(
        parse_os_release("PRETTY_NAME=\"\"\nNAME=Alpine\n"),
        ("Alpine".to_owned(), String::new())
    );
}

#[test]
fn uptime_is_humanized() {
    assert_eq!(format_uptime(0), "0m");
    assert_eq!(format_uptime(3660), "1h 1m");
    assert_eq!(format_uptime(90061), "1d 1h 1m");
}

#[test]
fn uptime_drops_zero_components_but_keeps_minutes_under_an_hour() {
    assert_eq!(format_uptime(59), "0m");
    assert_eq!(format_uptime(3600), "1h");
    assert_eq!(format_uptime(90000), "1d 1h");
}

#[test]
fn uptime_parses_the_first_float() {
    assert_eq!(parse_uptime("12345.67 45678.90\n"), 12345);
    assert_eq!(parse_uptime(""), 0);
    assert_eq!(parse_uptime("garbage\n"), 0);
    assert_eq!(parse_uptime("inf 0\n"), 0);
}

#[test]
fn read_uptime_uses_the_injected_path() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("uptime");
    std::fs::write(&path, "3661.42 20000.00\n").unwrap();
    assert_eq!(read_uptime(&path), 3661);
    assert_eq!(read_uptime(&dir.path().join("absent")), 0);
}

#[test]
fn checkupdates_counts_package_lines() {
    assert_eq!(parse_checkupdates(""), 0);
    assert_eq!(
        parse_checkupdates("linux 6.1.1-1 -> 6.1.2-1\nmesa 1:23 -> 1:24\n"),
        2
    );
    assert_eq!(parse_checkupdates("\n  \nlinux 1 -> 2\n\n"), 1);
}

#[test]
fn tool_version_is_the_first_non_empty_line() {
    assert_eq!(
        parse_tool_version("driftwm 0.1.0\n"),
        Some("driftwm 0.1.0".to_owned())
    );
    assert_eq!(
        parse_tool_version("\n  driftwm 0.2.0  \nmore\n"),
        Some("driftwm 0.2.0".to_owned())
    );
    assert_eq!(parse_tool_version(""), None);
    assert_eq!(parse_tool_version("  \n\t\n"), None);
}

#[test]
fn read_from_injected_paths_and_missing_files() {
    let dir = tempfile::tempdir().unwrap();
    let os = dir.path().join("os-release");
    let uptime = dir.path().join("uptime");
    std::fs::write(
        &os,
        "NAME=\"Arch Linux\"\nPRETTY_NAME=\"Arch Linux\"\nVERSION_ID=rolling\n",
    )
    .unwrap();
    std::fs::write(&uptime, "3661.42 20000.00\n").unwrap();

    let host = read_from(&os, &uptime);
    assert_eq!(host.distro, "Arch Linux");
    assert_eq!(host.version, "rolling");
    assert_eq!(host.uptime_secs, 3661);
    assert_eq!(host.shell_version, env!("CARGO_PKG_VERSION"));
    assert!(host.updates.is_none());

    let missing = read_from(&dir.path().join("absent"), &dir.path().join("absent"));
    assert_eq!(missing.distro, "Linux");
    assert_eq!(missing.version, "");
    assert_eq!(missing.uptime_secs, 0);
    assert!(missing.updates.is_none());
}

#[tokio::test]
async fn checkupdates_missing_binary_is_reported_once() {
    assert_eq!(
        check_updates("/nonexistent-cookieshell-checkupdates").await,
        Check::Missing
    );
}

#[tokio::test]
async fn checkupdates_error_exit_is_unavailable() {
    assert_eq!(check_updates("false").await, Check::Done(None));
}

/// `checkupdates` exits 2 when there is nothing to update; that is not an error.
#[cfg(unix)]
#[tokio::test]
async fn checkupdates_exit_two_means_up_to_date() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("up-to-date.sh");
    std::fs::write(&script, "#!/bin/sh\nexit 2\n").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let program = script.to_str().unwrap();
    assert_eq!(check_updates(program).await, Check::Done(Some(0)));
}
