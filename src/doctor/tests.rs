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
