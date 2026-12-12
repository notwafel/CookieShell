//! Fastfetch JSONC, logo mapping, presets and on-disk writes.

use super::*;
use cookieshell::config::Config;
use cookieshell::theme::parse_color;

const SOURCE: &str = "~/.config/cookieshell/logo.txt";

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

fn logo(name: &str) -> Fastfetch {
    Fastfetch {
        logo: name.to_owned(),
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
    let text = config_json(&preset("everything"), &theme(), SOURCE);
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

    let main = parse_json(&config_json(&preset("main"), &theme(), SOURCE));
    assert_eq!(
        structure(&main),
        [
            "title",
            "separator",
            "os",
            "host",
            "kernel",
            "uptime",
            "shell",
            "wm",
            "cpu",
            "memory"
        ]
    );

    let little = parse_json(&config_json(&preset("little"), &theme(), SOURCE));
    assert_eq!(
        structure(&little),
        ["title", "separator", "os", "shell", "cpu", "memory"]
    );
}

#[test]
fn config_json_sets_icons_and_theme_colors() {
    let value = parse_json(&config_json(&Fastfetch::default(), &theme(), SOURCE));
    assert_eq!(value["display"]["key"]["type"], "icon");
    assert_eq!(value["display"]["color"]["keys"], "#3366ff");
    assert_eq!(value["display"]["color"]["title"], "#3366ff");
    assert_eq!(value["logo"]["color"]["1"], "#3366ff");
}

#[test]
fn config_json_uses_words_and_drops_colors_when_off() {
    let cfg = Fastfetch {
        labels: "words".to_owned(),
        theme_colors: false,
        ..Fastfetch::default()
    };
    let value = parse_json(&config_json(&cfg, &theme(), SOURCE));
    assert_eq!(value["display"]["key"]["type"], "string");
    assert!(value["display"].get("color").is_none());
    assert!(value["logo"].get("color").is_none());
}

#[test]
fn logo_mapping_covers_cookie_distro_and_none() {
    let cookie = parse_json(&config_json(&Fastfetch::default(), &theme(), SOURCE));
    assert_eq!(cookie["logo"]["type"], "file");
    assert_eq!(cookie["logo"]["source"], SOURCE);

    let distro = parse_json(&config_json(&logo("distro"), &theme(), SOURCE));
    assert_eq!(distro["logo"]["type"], "builtin");
    assert!(distro["logo"].get("source").is_none());

    let none = parse_json(&config_json(&logo("none"), &theme(), SOURCE));
    assert_eq!(none["logo"]["type"], "none");
}

#[test]
fn logo_source_escapes_quotes_backslashes_and_controls() {
    let source = "~/.config/a\"b\\c\tline\nnext\r\u{1}/logo.txt";
    let value = parse_json(&config_json(&Fastfetch::default(), &theme(), source));
    assert_eq!(value["logo"]["source"], source);
}

#[test]
fn every_emitted_logo_type_is_accepted_by_fastfetch() {
    for name in ["cookie", "distro", "none", "unknown"] {
        let value = parse_json(&config_json(&logo(name), &theme(), SOURCE));
        let emitted = value["logo"]["type"].as_str().expect("string logo type");
        assert!(
            LOGO_TYPES.contains(&emitted),
            "{name} emits the accepted type {emitted}"
        );
    }
}

#[test]
fn logo_ascii_is_a_small_mascot_with_a_color_placeholder() {
    let lines: Vec<&str> = logo_ascii().lines().collect();
    assert!(!lines.is_empty());
    assert!(lines.len() <= 12, "at most twelve lines");
    assert!(lines.iter().any(|line| !line.trim().is_empty()));
    assert!(logo_ascii().contains("$1"));
    assert!(!logo_plain().contains("$1"));
}

#[test]
fn facts_follow_the_preset_and_use_host_data() {
    let host = host();
    let everything = facts(&preset("everything"), &host, "fish");
    let main = facts(&preset("main"), &host, "fish");
    let little = facts(&preset("little"), &host, "fish");
    assert!(everything.len() >= main.len());
    assert!(main.len() > little.len());
    assert!(
        everything
            .iter()
            .any(|(_, value)| value.contains("Arch Linux"))
    );
    assert!(main.iter().any(|(key, _)| *key == "host"));
    assert!(everything.iter().any(|(_, value)| value == "fish"));
    assert!(everything.iter().any(|(key, _)| *key == "cpu"));
    assert!(everything.iter().any(|(key, _)| *key == "memory"));
}

#[test]
fn os_does_not_repeat_a_version_already_in_the_name() {
    let mut host = host();
    host.distro = "Debian GNU/Linux 12 (bookworm)".to_owned();
    host.version = "12".to_owned();
    assert_eq!(os_value(&host), "Debian GNU/Linux 12 (bookworm)");
    host.version = "13".to_owned();
    assert_eq!(os_value(&host), "Debian GNU/Linux 12 (bookworm) 13");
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
fn config_paths_honor_xdg_config_home() {
    let home = std::path::Path::new("/home/u");
    assert_eq!(
        config_path_from(None, home),
        home.join(".config/fastfetch/config.jsonc")
    );
    assert_eq!(
        config_path_from(Some("/xdg"), home),
        std::path::Path::new("/xdg/fastfetch/config.jsonc")
    );
    assert_eq!(
        logo_path_from(Some("/xdg"), home),
        std::path::Path::new("/xdg/cookieshell/logo.txt")
    );
}

#[path = "tests/write.rs"]
mod write;
