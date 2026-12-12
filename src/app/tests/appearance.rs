//! Every shell surface builds with the default and the changed appearance.

use super::*;
use crate::config::Config;
use crate::model::desktops::DesktopView;
use crate::services::audio::AudioState;
use crate::services::mpris::{Playback, PlayerState};
use crate::services::weather::Weather;

fn player() -> PlayerState {
    PlayerState {
        status: Playback::Playing,
        title: "Song".to_owned(),
        artist: "Band".to_owned(),
        album: "Record".to_owned(),
        art_url: None,
        art: None,
        position_ms: 30_000,
        length_ms: Some(120_000),
        can_go_next: true,
        can_go_previous: true,
    }
}

fn build(cfg: Config) {
    let mut app = App::new(cfg);
    app.desktop_state.title = Some("vim".to_owned());
    app.desktop_state.views = vec![DesktopView {
        index: 0,
        label: "1".to_owned(),
        active: true,
        occupied: 2,
        apps: Vec::new(),
    }];
    app.weather = Some(Weather {
        temp_c: 3.0,
        code: 3,
        label: "Overcast".to_owned(),
    });
    app.audio = ServiceState::Ready(AudioState {
        volume: 45,
        muted: false,
        mic_volume: 0,
        mic_muted: false,
        mic_available: false,
    });
    app.music = ServiceState::Ready(player());
    app.menu.open = true;

    let _ = crate::surfaces::bar::view(&app);
    let _ = crate::surfaces::panel::view(&app);
    let _ = crate::surfaces::menu::surface(&app);
    let _ = crate::tabs::music::view(&app);
}

#[test]
fn surfaces_build_with_the_default_appearance() {
    build(Config::default());
}

#[test]
fn surfaces_build_with_every_appearance_field_changed() {
    let mut cfg = Config::default();
    let fonts = &mut cfg.appearance.fonts;
    fonts.size_percent = 140;
    fonts.emphasized_headings = true;
    fonts.rounded_letters = true;
    fonts.titles = "Fira Sans".to_owned();
    fonts.text = "Fira Sans".to_owned();
    fonts.descriptions = "Fira Sans".to_owned();
    fonts.numbers = "Fira Sans".to_owned();
    fonts.monospace = "Iosevka".to_owned();
    fonts.icons = "Iosevka".to_owned();
    cfg.appearance.shapes.shape = "cookie 6".to_owned();
    cfg.appearance.shapes.corners = 2.0;
    cfg.appearance.components.slider_thickness = 2.0;
    cfg.appearance.components.wavy_progress = false;
    cfg.appearance.components.progress_thickness = 12;
    cfg.appearance.components.icons_in_switches = false;
    let windows = &mut cfg.appearance.windows;
    windows.border = 4;
    windows.corner_radius = 28;
    windows.shadows = false;
    windows.shadow_thickness = 28;
    windows.shadow_intensity = 90;
    windows.shell_shadows = true;
    windows.shell_bar = true;
    windows.shell_panels = true;
    windows.shell_widgets = true;
    windows.shell_notifications = true;
    windows.shell_thickness = 30;
    windows.shell_intensity = 80;

    build(cfg);
}

#[test]
fn music_tab_builds_with_and_without_the_wave() {
    for wavy in [false, true] {
        let mut cfg = Config::default();
        cfg.appearance.components.wavy_progress = wavy;
        cfg.appearance.components.progress_thickness = 10;
        let mut app = App::new(cfg);
        app.music = ServiceState::Ready(player());
        let _ = crate::tabs::music::view(&app);
    }
}
