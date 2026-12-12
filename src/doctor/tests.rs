//! Blur-rule detection and config path tests for `doctor`.

use super::*;
use std::os::unix::fs::PermissionsExt;

#[test]
fn executable_bit_is_required() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("tool");
    std::fs::write(&path, b"").unwrap();
    assert!(!is_executable(&path));
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(is_executable(&path));
    assert!(!is_executable(dir.path()));
}

#[test]
fn detects_blur_window_rule() {
    assert!(blur_rule_present(
        "[[window_rules]]\napp_id = \"cookieshell-bar\"\nblur = true\n"
    ));
    assert!(!blur_rule_present(
        "[[window_rules]]\napp_id = \"cookieshell-bar\"\nblur = false\n"
    ));
    assert!(!blur_rule_present("not toml ["));
}

#[test]
fn driftwm_config_prefers_xdg() {
    let path = driftwm_config_path_from(
        Some(std::ffi::OsStr::new("/xdg")),
        Some(std::ffi::OsStr::new("/home/u")),
    )
    .unwrap();
    assert_eq!(path, PathBuf::from("/xdg/driftwm/config.toml"));
    let path = driftwm_config_path_from(None, Some(std::ffi::OsStr::new("/home/u"))).unwrap();
    assert_eq!(path, PathBuf::from("/home/u/.config/driftwm/config.toml"));
    assert!(driftwm_config_path_from(None, None).is_none());
}

#[test]
fn parses_vm_rss_from_status() {
    let status = "Name:\tcookieshell\nVmPeak:\t 900000 kB\nVmRSS:\t 120456 kB\nThreads:\t9\n";
    assert_eq!(perf::parse_vm_rss(status), Some(120_456));
    assert_eq!(perf::parse_vm_rss("Name:\tcookieshell\n"), None);
    assert_eq!(perf::parse_vm_rss("VmRSS:\t bad kB\n"), None);
}

#[test]
fn parses_cpu_ticks_from_stat() {
    // Fields 14 and 15 are utime and stime; the command name may have spaces.
    let stat = "123 (my shell) S 1 2 3 4 5 6 7 8 9 10 11 12 0 0 20 0 1 0 100 0";
    assert_eq!(perf::parse_cpu_ticks(stat), Some(23));
    assert_eq!(perf::parse_cpu_ticks("123 (no closing paren"), None);
    assert_eq!(perf::parse_cpu_ticks("123 (short) S 1 2"), None);
}
