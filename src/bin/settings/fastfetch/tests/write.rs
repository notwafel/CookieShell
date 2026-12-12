//! On-disk writes: backup, atomic replace and the disabled no-op.

use super::*;

#[test]
fn write_backs_up_a_foreign_config() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let path = config_path(home);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "// hand written\n{}\n").unwrap();

    write(home, &Fastfetch::default(), &theme()).unwrap();
    let written = std::fs::read_to_string(&path).unwrap();
    assert!(written.contains(MARKER));
    let backup = std::fs::read_to_string(home.join(".config/fastfetch/config.jsonc.bak")).unwrap();
    assert!(backup.contains("hand written"));
    assert!(logo_path(home).exists());
}

#[test]
fn write_backs_up_non_utf8_content_byte_for_byte() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let path = config_path(home);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let foreign = [0xff_u8, 0xfe, b'{', b'}'];
    std::fs::write(&path, foreign).unwrap();

    write(home, &Fastfetch::default(), &theme()).unwrap();
    let backup = std::fs::read(home.join(".config/fastfetch/config.jsonc.bak")).unwrap();
    assert_eq!(backup, foreign);
    assert!(std::fs::read_to_string(&path).unwrap().contains(MARKER));
}

#[test]
fn write_reports_an_unreadable_foreign_config() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let path = config_path(home);
    std::fs::create_dir_all(&path).unwrap();

    assert!(write(home, &Fastfetch::default(), &theme()).is_err());
}

#[test]
fn write_does_not_back_up_its_own_config() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    write(home, &Fastfetch::default(), &theme()).unwrap();
    write(home, &Fastfetch::default(), &theme()).unwrap();
    assert!(!home.join(".config/fastfetch/config.jsonc.bak").exists());
}

#[test]
fn write_skips_everything_when_disabled() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let cfg = Fastfetch {
        enabled: false,
        ..Fastfetch::default()
    };
    write(home, &cfg, &theme()).unwrap();
    assert!(!config_path(home).exists());
    assert!(!logo_path(home).exists());
}
