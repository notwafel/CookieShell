//! Fastfetch JSONC, logo mapping, presets and on-disk writes.

use super::*;
use cookieshell::config::Config;
use cookieshell::theme::parse_color;

fn host() -> HostInfo {
    HostInfo {
        distro: "Arch Linux".to_owned(),
        version: "rolling".to_owned(),
        kernel: "6.12.1".to_owned(),
        hostname: "cookiebox".to_owned(),
        uptime_secs: Some(3660),
        session: "wayland".to_owned(),
        driftwm: Some("driftwm 0.4.0".to_owned()),
        shell_version: "0.1.0".to_owned(),
        updates: None,
        cpu: "AMD Ryzen 7".to_owned(),
        memory: "7.8 / 15.4 GiB".to_owned(),
    }
}

fn theme() -> Theme {
    let mut config = Config::default();
    config.bar.accent = "#3366ff".to_owned();
    Theme::from_config(&config)
}

fn preset(info: &str) -> Fastfetch {
    Fastfetch {
        info: info.to_owned(),
        ..Fastfetch::default()
    }
}

/// Strip `//` comment lines, then parse as strict JSON.
fn parse_json(text: &str) -> serde_json::Value {
    let stripped = text
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    serde_json::from_str(&stripped).expect("valid JSON after stripping comments")
}

fn structure(value: &serde_json::Value) -> Vec<String> {
    value["structure"]
        .as_array()
        .expect("structure array")
        .iter()
        .map(|item| item.as_str().expect("string").to_owned())
        .collect()
}

#[test]
fn config_json_is_valid_jsonc_for_every_preset() {
    let text = config_json(&preset("everything"), &host(), &theme());
    assert!(text.starts_with(HEADER));
    let value = parse_json(&text);
    assert_eq!(
        structure(&value),
        [
            "title",
            "separator",
            "os",
            "host",
            "kernel",
            "uptime",
            "packages",
            "shell",
            "wm",
            "de",
            "cpu",
            "gpu",
            "memory",
            "disk",
            "localip",
        ]
    );

    let main = parse_json(&config_json(&preset("main"), &host(), &theme()));
    assert_eq!(
        structure(&main),
        [
            "title",
            "separator",
            "os",
            "kernel",
            "uptime",
            "shell",
            "wm",
            "cpu",
            "memory"
        ]
    );

    let little = parse_json(&config_json(&preset("little"), &host(), &theme()));
    assert_eq!(
        structure(&little),
        ["title", "separator", "os", "shell", "cpu", "memory"]
    );
}

#[test]
fn config_json_sets_icons_and_theme_colors() {
    let value = parse_json(&config_json(&Fastfetch::default(), &host(), &theme()));
    assert_eq!(value["display"]["key"]["type"], "icon");
    assert_eq!(value["display"]["color"]["keys"], "#3366ff");
    assert_eq!(value["display"]["color"]["title"], "#3366ff");
}

#[test]
fn config_json_uses_words_and_drops_colors_when_off() {
    let cfg = Fastfetch {
        labels: "words".to_owned(),
        theme_colors: false,
        ..Fastfetch::default()
    };
    let value = parse_json(&config_json(&cfg, &host(), &theme()));
    assert_eq!(value["display"]["key"]["type"], "string");
    assert!(value["display"].get("color").is_none());
}

#[test]
fn logo_mapping_covers_cookie_distro_and_none() {
    let cookie = parse_json(&config_json(&Fastfetch::default(), &host(), &theme()));
    assert_eq!(cookie["logo"]["type"], "file");
    assert_eq!(cookie["logo"]["source"], LOGO_SOURCE);

    let distro = Fastfetch {
        logo: "distro".to_owned(),
        ..Fastfetch::default()
    };
    let value = parse_json(&config_json(&distro, &host(), &theme()));
    assert_eq!(value["logo"]["type"], "distro");
    assert!(value["logo"].get("source").is_none());

    let none = Fastfetch {
        logo: "none".to_owned(),
        ..Fastfetch::default()
    };
    let value = parse_json(&config_json(&none, &host(), &theme()));
    assert_eq!(value["logo"]["type"], "none");
}

#[test]
fn logo_ascii_is_a_small_mascot() {
    let lines: Vec<&str> = logo_ascii().lines().collect();
    assert!(!lines.is_empty());
    assert!(lines.len() <= 12, "at most twelve lines");
    assert!(lines.iter().any(|line| !line.trim().is_empty()));
}

#[test]
fn facts_shrink_with_the_preset_and_use_host_data() {
    let host = host();
    let everything = facts(&preset("everything"), &host, "fish");
    let main = facts(&preset("main"), &host, "fish");
    let little = facts(&preset("little"), &host, "fish");
    assert!(everything.len() > main.len());
    assert!(main.len() > little.len());
    assert!(
        everything
            .iter()
            .any(|(_, value)| value.contains("Arch Linux"))
    );
    assert!(everything.iter().any(|(_, value)| value == "fish"));
    assert!(everything.iter().any(|(key, _)| *key == "cpu"));
    assert!(everything.iter().any(|(key, _)| *key == "memory"));
}

#[test]
fn label_icons_are_short_glyphs() {
    for key in [
        "os", "host", "kernel", "uptime", "shell", "wm", "cpu", "memory",
    ] {
        let glyph = label_icon(key);
        assert!(!glyph.is_empty());
        assert_eq!(glyph.chars().count(), 1, "{key} has one glyph");
    }
    assert_eq!(label_icon("unknown"), "·");
}

#[test]
fn names_normalize_with_safe_fallbacks() {
    assert_eq!(normalize_logo("DISTRO"), "distro");
    assert_eq!(normalize_logo("none"), "none");
    assert_eq!(normalize_logo("nope"), "cookie");
    assert_eq!(normalize_info("everything"), "everything");
    assert_eq!(normalize_info("little"), "little");
    assert_eq!(normalize_info("nope"), "main");
    assert_eq!(normalize_labels("words"), "words");
    assert_eq!(normalize_labels("nope"), "icons");
}

#[test]
fn hex_formats_the_accent() {
    let accent = parse_color("#3366ff").expect("accent");
    assert_eq!(hex(accent), "#3366ff");
}

#[test]
fn write_backs_up_a_foreign_config() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let path = config_path(home);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "// hand written\n{}\n").unwrap();

    write(home, &Fastfetch::default(), &host(), &theme()).unwrap();
    let written = std::fs::read_to_string(&path).unwrap();
    assert!(written.contains(MARKER));
    let backup = std::fs::read_to_string(home.join(".config/fastfetch/config.jsonc.bak")).unwrap();
    assert!(backup.contains("hand written"));
    assert!(logo_path(home).exists());
}

#[test]
fn write_does_not_back_up_its_own_config() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    write(home, &Fastfetch::default(), &host(), &theme()).unwrap();
    write(home, &Fastfetch::default(), &host(), &theme()).unwrap();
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
    write(home, &cfg, &host(), &theme()).unwrap();
    assert!(!config_path(home).exists());
    assert!(!logo_path(home).exists());
}
