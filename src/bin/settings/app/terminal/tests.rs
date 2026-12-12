//! Terminal page edits: Fastfetch writes, shell init and resets.

use super::*;
use crate::message::Message;
use crate::pages::desktop::DesktopTab;
use cookieshell::config::{Config, Fastfetch, Terminal};

/// A settings instance whose writes land in a temp home.
fn settings() -> (Settings, tempfile::TempDir) {
    let dir = tempfile::tempdir().expect("temp home");
    let mut settings = Settings::new(Config::default());
    settings.home = dir.path().to_path_buf();
    (settings, dir)
}

fn read(path: &std::path::Path) -> String {
    std::fs::read_to_string(path).expect("read written file")
}

#[test]
fn enabling_writes_the_config_and_fish_drop_in_then_disabling_keeps_the_config() {
    let (mut settings, dir) = settings();
    let _ = settings.update(Message::FastfetchLogo("distro".to_owned()));
    let config = dir.path().join(".config/fastfetch/config.jsonc");
    let drop_in = dir.path().join(".config/fish/conf.d/cookieshell.fish");
    assert!(config.exists());
    assert!(read(&drop_in).contains(cookieshell::util::rc_block::BODY));

    let _ = settings.update(Message::TerminalToggle(false));
    assert!(!settings.config.terminal.fastfetch.enabled);
    assert!(!drop_in.exists(), "disabling removes the drop-in");
    assert!(config.exists(), "the config stays");
    assert!(settings.save.dirty);
}

#[test]
fn changing_the_shell_touches_only_that_shell() {
    let (mut settings, dir) = settings();
    let bashrc = dir.path().join(".bashrc");
    std::fs::write(&bashrc, "# bash\n").unwrap();

    let _ = settings.update(Message::ShellSelected("zsh".to_owned()));
    assert_eq!(settings.config.terminal.shell, "zsh");
    let zshrc = read(&dir.path().join(".zshrc"));
    assert!(zshrc.contains(cookieshell::util::rc_block::START));
    assert_eq!(read(&bashrc), "# bash\n");
    assert!(settings.save.dirty);
}

#[test]
fn an_unknown_shell_falls_back_to_fish() {
    let (mut settings, dir) = settings();
    let _ = settings.update(Message::ShellSelected("bash".to_owned()));
    let _ = settings.update(Message::ShellSelected("nushell".to_owned()));
    assert_eq!(settings.config.terminal.shell, "fish");
    assert!(
        dir.path()
            .join(".config/fish/conf.d/cookieshell.fish")
            .exists()
    );
}

#[test]
fn preset_changes_reach_the_generated_config() {
    let (mut settings, dir) = settings();
    let _ = settings.update(Message::FastfetchLogo("distro".to_owned()));
    let _ = settings.update(Message::FastfetchInfo("everything".to_owned()));
    let _ = settings.update(Message::FastfetchLabels("words".to_owned()));
    let _ = settings.update(Message::FastfetchColors(false));

    let fastfetch = &settings.config.terminal.fastfetch;
    assert_eq!(fastfetch.logo, "distro");
    assert_eq!(fastfetch.info, "everything");
    assert_eq!(fastfetch.labels, "words");
    assert!(!fastfetch.theme_colors);

    let text = read(&dir.path().join(".config/fastfetch/config.jsonc"));
    assert!(text.contains("\"type\": \"builtin\""));
    assert!(text.contains("\"type\": \"string\""));
    assert!(text.contains("\"packages\""));
    assert!(!text.contains("\"color\""));
}

#[test]
fn setting_the_same_values_does_not_mark_dirty() {
    let (mut settings, _dir) = settings();
    for message in [
        Message::TerminalToggle(true),
        Message::FastfetchLogo("cookie".to_owned()),
        Message::FastfetchInfo("main".to_owned()),
        Message::FastfetchLabels("icons".to_owned()),
        Message::FastfetchColors(true),
        Message::ShellSelected("fish".to_owned()),
    ] {
        let _ = settings.update(message);
    }
    assert!(!settings.save.dirty);
}

#[test]
fn reset_restores_the_terminal_defaults() {
    let (mut settings, dir) = settings();
    let _ = settings.update(Message::ShellSelected("bash".to_owned()));
    let _ = settings.update(Message::FastfetchLogo("none".to_owned()));
    let _ = settings.update(Message::ResetTerminal);
    assert_eq!(settings.config.terminal, Terminal::default());
    assert!(settings.save.dirty);
    assert!(
        dir.path()
            .join(".config/fish/conf.d/cookieshell.fish")
            .exists()
    );
}

#[test]
fn resetting_unchanged_terminal_does_not_mark_dirty() {
    let (mut settings, _dir) = settings();
    let _ = settings.update(Message::ResetTerminal);
    assert!(!settings.save.dirty);
}

#[test]
fn the_terminal_section_round_trips_through_toml() {
    let mut config = Config::default();
    config.terminal.shell = "zsh".to_owned();
    config.terminal.fastfetch = Fastfetch {
        enabled: false,
        logo: "none".to_owned(),
        info: "little".to_owned(),
        labels: "words".to_owned(),
        theme_colors: false,
    };
    let text = toml::to_string_pretty(&config).unwrap();
    let parsed: Config = toml::from_str(&text).unwrap();
    assert_eq!(parsed.terminal, config.terminal);
}

#[test]
fn switching_desktop_tabs_does_not_mark_the_config_dirty() {
    let (mut settings, _dir) = settings();
    let _ = settings.update(Message::DesktopTab(DesktopTab::InfinityDesktop));
    assert_eq!(settings.desktop_tab, DesktopTab::InfinityDesktop);
    assert!(!settings.save.dirty);
}

#[test]
fn disabling_after_a_shell_switch_removes_every_shells_init() {
    let (mut settings, dir) = settings();
    let _ = settings.update(Message::FastfetchLogo("distro".to_owned()));
    let _ = settings.update(Message::ShellSelected("bash".to_owned()));
    let bashrc = dir.path().join(".bashrc");
    let drop_in = dir.path().join(".config/fish/conf.d/cookieshell.fish");
    assert!(read(&bashrc).contains(cookieshell::util::rc_block::START));
    assert!(drop_in.exists());

    let _ = settings.update(Message::TerminalToggle(false));
    assert!(!read(&bashrc).contains(cookieshell::util::rc_block::START));
    assert!(!drop_in.exists());
}

#[test]
fn an_accent_change_regenerates_the_fastfetch_config() {
    let (mut settings, dir) = settings();
    let _ = settings.update(Message::FastfetchLogo("distro".to_owned()));
    let config = dir.path().join(".config/fastfetch/config.jsonc");
    assert!(read(&config).contains("#8ab4ff"));

    settings.config.bar.accent = "#ff0000".to_owned();
    settings.refresh_theme();
    assert!(read(&config).contains("#ff0000"));
}
