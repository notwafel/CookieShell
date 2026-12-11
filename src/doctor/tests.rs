//! Blur-rule detection and config path tests for `doctor`.

use super::*;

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
