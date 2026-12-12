//! Appearance and terminal config tests: defaults, round-trip and clamping.

use super::*;

#[test]
fn appearance_defaults_match_the_documented_schema() {
    let appearance = Appearance::default();
    assert_eq!(appearance.colors.palette, "gray");
    assert_eq!(appearance.colors.wallpaper, "");
    assert_eq!(appearance.fonts.size_percent, 100);
    assert!(!appearance.fonts.emphasized_headings);
    assert_eq!(appearance.fonts.monospace, "JetBrainsMono Nerd Font");
    assert_eq!(appearance.fonts.icons, "JetBrainsMono Nerd Font");
    assert_eq!(appearance.shapes.shape, "flower");
    assert_eq!(appearance.shapes.corners, 1.0);
    assert!(appearance.components.icons_in_switches);
    assert_eq!(appearance.components.slider_thickness, 0.9);
    assert!(appearance.components.wavy_progress);
    assert_eq!(appearance.components.progress_thickness, 4);
    assert_eq!(appearance.cursors.size, 24);
    assert_eq!(appearance.windows.corner_radius, 16);
    assert!(appearance.windows.shadows);
    assert!(!appearance.windows.shell_bar);
    assert_eq!(appearance.windows.shell_intensity, 45);
    let terminal = Terminal::default();
    assert_eq!(terminal.shell, "fish");
    assert_eq!(terminal.fastfetch.logo, "cookie");
    assert_eq!(terminal.fastfetch.info, "main");
}

#[test]
fn config_round_trips_through_toml() {
    let config = Config::default();
    let text = toml::to_string_pretty(&config).unwrap();
    let parsed: Config = toml::from_str(&text).unwrap();
    assert_eq!(parsed, config);
}

#[test]
fn config_round_trips_with_every_section_edited() {
    let mut config = Config::default();
    config.appearance.colors.palette = "navy".to_owned();
    config.appearance.colors.wallpaper = "/tmp/wall.png".to_owned();
    config.appearance.fonts.size_percent = 120;
    config.appearance.fonts.emphasized_headings = true;
    config.appearance.fonts.rounded_letters = true;
    config.appearance.fonts.titles = "Fira Sans".to_owned();
    config.appearance.shapes.shape = "cookie6".to_owned();
    config.appearance.shapes.corners = 1.4;
    config.appearance.components.icons_in_switches = false;
    config.appearance.components.slider_thickness = 1.2;
    config.appearance.components.wavy_progress = false;
    config.appearance.components.progress_thickness = 6;
    config.appearance.cursors.size = 32;
    config.appearance.cursors.theme = "Bibata".to_owned();
    config.appearance.windows.border = 1;
    config.appearance.windows.shadow_intensity = 20;
    config.terminal.shell = "zsh".to_owned();
    config.terminal.fastfetch.logo = "distro".to_owned();
    let text = toml::to_string_pretty(&config).unwrap();
    let parsed: Config = toml::from_str(&text).unwrap();
    assert_eq!(parsed, config);
}

#[test]
fn font_section_round_trips() {
    let fonts = Fonts {
        size_percent: 115,
        emphasized_headings: true,
        rounded_letters: true,
        titles: "Fira Sans".to_owned(),
        text: "Inter".to_owned(),
        descriptions: "Inter Display".to_owned(),
        numbers: "Inter".to_owned(),
        monospace: "Iosevka".to_owned(),
        icons: "JetBrainsMono Nerd Font".to_owned(),
    };
    let mut config = Config::default();
    config.appearance.fonts = fonts.clone();

    let text = toml::to_string_pretty(&config).unwrap();
    assert!(text.contains("[appearance.fonts]"));
    let parsed: Config = toml::from_str(&text).unwrap();
    assert_eq!(parsed.appearance.fonts, fonts);
}

#[test]
fn shapes_section_round_trips() {
    let mut config = Config::default();
    config.appearance.shapes.shape = "soft burst".to_owned();
    config.appearance.shapes.corners = 1.35;

    let text = toml::to_string_pretty(&config).unwrap();
    assert!(text.contains("[appearance.shapes]"));
    let parsed: Config = toml::from_str(&text).unwrap();
    assert_eq!(parsed.appearance.shapes, config.appearance.shapes);
}

#[test]
fn components_section_round_trips() {
    let mut config = Config::default();
    config.appearance.components.icons_in_switches = false;
    config.appearance.components.slider_thickness = 1.35;
    config.appearance.components.wavy_progress = false;
    config.appearance.components.progress_thickness = 9;

    let text = toml::to_string_pretty(&config).unwrap();
    assert!(text.contains("[appearance.components]"));
    let parsed: Config = toml::from_str(&text).unwrap();
    assert_eq!(parsed.appearance.components, config.appearance.components);
}

#[test]
fn cursors_section_round_trips() {
    let mut config = Config::default();
    config.appearance.cursors.size = 40;
    config.appearance.cursors.theme = "Bibata-Modern-Ice".to_owned();

    let text = toml::to_string_pretty(&config).unwrap();
    assert!(text.contains("[appearance.cursors]"));
    let parsed: Config = toml::from_str(&text).unwrap();
    assert_eq!(parsed.appearance.cursors, config.appearance.cursors);
}

#[test]
fn windows_section_round_trips() {
    let mut config = Config::default();
    let windows = &mut config.appearance.windows;
    windows.border = 2;
    windows.corner_radius = 20;
    windows.shadows = false;
    windows.shadow_thickness = 24;
    windows.shadow_intensity = 80;
    windows.shell_shadows = true;
    windows.shell_bar = true;
    windows.shell_panels = false;
    windows.shell_widgets = true;
    windows.shell_notifications = false;
    windows.shell_thickness = 10;
    windows.shell_intensity = 30;

    let text = toml::to_string_pretty(&config).unwrap();
    assert!(text.contains("[appearance.windows]"));
    let parsed: Config = toml::from_str(&text).unwrap();
    assert_eq!(parsed.appearance.windows, config.appearance.windows);
}

#[test]
fn normalized_clamps_out_of_range_values() {
    let mut config = Config::default();
    config.appearance.fonts.size_percent = 999;
    config.appearance.shapes.corners = 0.1;
    config.appearance.components.slider_thickness = 9.0;
    config.appearance.components.progress_thickness = 0;
    config.appearance.cursors.size = 4;
    config.appearance.windows.border = 99;
    config.appearance.windows.corner_radius = 99;
    config.appearance.windows.shadow_intensity = -20;
    config.appearance.windows.shell_intensity = 400;
    config.appearance.windows.shadow_thickness = 500;
    config.appearance.windows.shell_thickness = 500;

    let normalized = config.normalized();
    assert_eq!(normalized.appearance.fonts.size_percent, 140);
    assert_eq!(normalized.appearance.shapes.corners, 0.5);
    assert_eq!(normalized.appearance.components.slider_thickness, 2.0);
    assert_eq!(normalized.appearance.components.progress_thickness, 1);
    assert_eq!(normalized.appearance.cursors.size, 16);
    assert_eq!(normalized.appearance.windows.border, 8);
    assert_eq!(normalized.appearance.windows.corner_radius, 32);
    assert_eq!(normalized.appearance.windows.shadow_intensity, 0);
    assert_eq!(normalized.appearance.windows.shell_intensity, 100);
    assert_eq!(normalized.appearance.windows.shadow_thickness, 32);
    assert_eq!(normalized.appearance.windows.shell_thickness, 32);
}

#[test]
fn normalized_keeps_window_shadow_thickness_up_to_32() {
    let mut config = Config::default();
    config.appearance.windows.shadow_thickness = 32;
    config.appearance.windows.shell_thickness = 32;
    let normalized = config.normalized();
    assert_eq!(normalized.appearance.windows.shadow_thickness, 32);
    assert_eq!(normalized.appearance.windows.shell_thickness, 32);
}

#[test]
fn normalized_keeps_values_inside_the_ranges() {
    let config = Config::default();
    assert_eq!(config.normalized(), config);
}

#[test]
fn normalized_replaces_a_non_finite_corner_multiplier() {
    let mut config = Config::default();
    config.appearance.shapes.corners = f32::NAN;
    assert_eq!(config.normalized().appearance.shapes.corners, 1.0);
}

#[test]
fn terminal_shell_parses_known_names_and_falls_back_to_fish() {
    for (name, expected) in [
        ("fish", Shell::Fish),
        ("zsh", Shell::Zsh),
        ("bash", Shell::Bash),
        ("ZSH", Shell::Zsh),
        ("unknown", Shell::Fish),
        ("", Shell::Fish),
    ] {
        let terminal = Terminal {
            shell: name.to_owned(),
            ..Terminal::default()
        };
        assert_eq!(terminal.shell(), expected, "{name}");
    }
}
