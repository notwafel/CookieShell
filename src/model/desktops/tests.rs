use super::*;
use crate::config::{DesktopItem, Desktops};
use crate::ipc::proto::{OutputInfo, ScreenWindow, StateSnapshot, WindowInfo};

fn set_with(points: &[(f64, f64)]) -> DesktopSet {
    set_with_radius(points, 900.0)
}

fn set_with_radius(points: &[(f64, f64)], radius: f64) -> DesktopSet {
    let items = points
        .iter()
        .enumerate()
        .map(|(i, (x, y))| DesktopItem {
            name: format!("d{i}"),
            label: (i + 1).to_string(),
            x: *x,
            y: *y,
            zoom: 1.0,
        })
        .collect();
    DesktopSet::from_config(&Desktops {
        active_radius: radius,
        items,
        ..Desktops::default()
    })
}

fn set_named(items: &[(&str, &str)]) -> DesktopSet {
    let items = items
        .iter()
        .enumerate()
        .map(|(i, (name, label))| DesktopItem {
            name: (*name).to_owned(),
            label: (*label).to_owned(),
            x: i as f64 * 2000.0,
            y: 0.0,
            zoom: 1.0,
        })
        .collect();
    DesktopSet::from_config(&Desktops {
        items,
        ..Desktops::default()
    })
}

fn snap(cam: [f64; 2], windows: Vec<WindowInfo>) -> StateSnapshot {
    StateSnapshot {
        camera: Some(cam),
        windows,
        ..StateSnapshot::default()
    }
}

fn win(id: u64, app_id: &str, x: f64, y: f64, focused: bool) -> WindowInfo {
    WindowInfo {
        id,
        app_id: app_id.to_owned(),
        position: [x, y],
        is_focused: focused,
        ..WindowInfo::default()
    }
}

fn win_focused(id: u64, app_id: &str, title: &str) -> WindowInfo {
    WindowInfo {
        id,
        app_id: app_id.to_owned(),
        title: title.to_owned(),
        is_focused: true,
        ..WindowInfo::default()
    }
}

#[test]
fn window_belongs_to_nearest_desktop() {
    let set = set_with(&[(0.0, 0.0), (2000.0, 0.0)]);
    let s = snap([0.0, 0.0], vec![win(1, "a", 1900.0, 0.0, false)]);
    let st = set.views(&s, None);
    assert_eq!(st.views[1].occupied, 1);
    assert_eq!(st.views[0].occupied, 0);
}

#[test]
fn active_desktop_has_hysteresis_beyond_radius() {
    let set = set_with_radius(&[(0.0, 0.0), (2000.0, 0.0)], 900.0);
    // Nearest is desktop 0 at 1000 > 900: the previous desktop 1 is kept.
    let far = snap([1000.0, 0.0], vec![]);
    assert_eq!(set.views(&far, Some(1)).active, Some(1));
    // Nearest is desktop 1 at 800 <= 900: switch.
    let near = snap([1200.0, 0.0], vec![]);
    assert_eq!(set.views(&near, Some(0)).active, Some(1));
}

#[test]
fn widgets_pinned_and_fullscreen_are_not_occupancy() {
    let set = set_with(&[(0.0, 0.0)]);
    let mut w = win(1, "a", 0.0, 0.0, false);
    w.is_widget = true;
    let mut s = snap([0.0, 0.0], vec![w]);
    s.fullscreen = Some(ScreenWindow {
        id: 2,
        ..Default::default()
    });
    s.pinned = vec![ScreenWindow {
        id: 3,
        ..Default::default()
    }];
    s.windows.push(win(2, "b", 0.0, 0.0, false));
    s.windows.push(win(3, "c", 0.0, 0.0, false));
    assert_eq!(set.views(&s, None).views[0].occupied, 0);
}

#[test]
fn resolve_target_accepts_index_name_next_prev() {
    let set = set_named(&[("main", "1"), ("web", "2")]);
    assert_eq!(set.resolve_target("2", None), Some(1));
    assert_eq!(set.resolve_target("web", None), Some(1));
    assert_eq!(set.resolve_target("next", Some(1)), Some(0));
    assert_eq!(set.resolve_target("prev", Some(0)), Some(1));
    assert_eq!(set.resolve_target("nope", None), None);
}

#[test]
fn next_and_prev_start_from_the_ends() {
    let set = set_named(&[("main", "1"), ("web", "2"), ("chat", "3")]);
    assert_eq!(set.resolve_target("next", None), Some(0));
    assert_eq!(set.resolve_target("prev", None), Some(2));
    assert_eq!(set.resolve_target("next", Some(9)), Some(0));
    assert_eq!(set.resolve_target("prev", Some(9)), Some(2));
}

#[test]
fn focused_title_is_reported() {
    let set = set_with(&[(0.0, 0.0)]);
    let s = snap([0.0, 0.0], vec![win_focused(1, "kitty", "vim src/main.rs")]);
    let st = set.views(&s, None);
    assert_eq!(st.title.as_deref(), Some("vim src/main.rs"));
    assert_eq!(st.focused_app.as_deref(), Some("kitty"));
}

#[test]
fn empty_config_has_no_views_or_active() {
    let set = DesktopSet::from_config(&Desktops::default());
    let st = set.views(
        &snap([0.0, 0.0], vec![win(1, "a", 0.0, 0.0, false)]),
        Some(0),
    );
    assert_eq!(st.active, None);
    assert!(st.views.is_empty());
    assert_eq!(st.title, None);
    assert_eq!(set.resolve_target("next", None), None);
}

#[test]
fn output_camera_wins_over_top_level_camera() {
    let mut s = snap([2000.0, 0.0], vec![]);
    s.outputs = vec![OutputInfo {
        name: "DP-1".to_owned(),
        camera: [0.0, 0.0],
        ..OutputInfo::default()
    }];
    let set = set_with(&[(0.0, 0.0), (2000.0, 0.0)]).with_output("DP-1");
    assert_eq!(set.views(&s, None).active, Some(0));
    let auto = set_with(&[(0.0, 0.0), (2000.0, 0.0)]).with_output("auto");
    assert_eq!(auto.views(&s, None).active, Some(1));
    // Configured output is absent from the snapshot: top-level camera wins.
    let missing = set_with(&[(0.0, 0.0), (2000.0, 0.0)]).with_output("HDMI-1");
    assert_eq!(missing.views(&s, None).active, Some(1));
}

#[test]
fn missing_camera_keeps_previous() {
    let set = set_with(&[(0.0, 0.0), (2000.0, 0.0)]);
    let s = StateSnapshot::default();
    assert_eq!(set.views(&s, Some(1)).active, Some(1));
    assert_eq!(set.views(&s, None).active, None);
}

#[test]
fn non_finite_camera_keeps_previous() {
    let set = set_with(&[(0.0, 0.0)]);
    let st = set.views(&snap([f64::NAN, 0.0], vec![]), Some(0));
    assert_eq!(st.active, Some(0));
}

#[test]
fn anchor_reports_position_and_zoom() {
    let set = set_with(&[(10.0, -20.0), (2000.0, 0.0)]);
    assert_eq!(set.anchor(0), Some((10.0, -20.0, 1.0)));
    assert_eq!(set.anchor(2), None);
}

#[test]
fn suspended_windows_do_not_count() {
    let set = set_with(&[(0.0, 0.0)]);
    let mut w = win(1, "a", 0.0, 0.0, false);
    w.suspended = true;
    let st = set.views(&snap([0.0, 0.0], vec![w]), None);
    assert_eq!(st.views[0].occupied, 0);
}

#[test]
fn apps_are_deduplicated_per_desktop() {
    let set = set_with(&[(0.0, 0.0)]);
    let s = snap(
        [0.0, 0.0],
        vec![
            win(1, "kitty", 0.0, 0.0, false),
            win(2, "kitty", 10.0, 0.0, false),
            win(3, "firefox", 20.0, 0.0, false),
        ],
    );
    let st = set.views(&s, None);
    assert_eq!(st.views[0].occupied, 3);
    assert_eq!(st.views[0].apps, vec!["kitty", "firefox"]);
}

#[test]
fn resolve_target_rejects_out_of_range_index() {
    let set = set_named(&[("main", "1"), ("web", "2")]);
    assert_eq!(set.resolve_target("0", None), None);
    assert_eq!(set.resolve_target("3", None), None);
    assert_eq!(set.resolve_target("WEB", None), Some(1));
}

#[test]
fn name_match_is_case_insensitive_beyond_ascii() {
    let set = set_named(&[("Główny", "1")]);
    assert_eq!(set.resolve_target("główny", None), Some(0));
}

#[test]
fn camera_far_from_every_desktop_keeps_previous() {
    let set = set_with_radius(&[(0.0, 0.0), (2000.0, 0.0)], 500.0);
    let far = snap([5000.0, 0.0], vec![]);
    assert_eq!(set.views(&far, Some(0)).active, Some(0));
    assert_eq!(set.views(&far, None).active, None);
}
