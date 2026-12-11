//! Desktop model: window assignment, active tracking and target resolution.
//!
//! Pure data in, pure data out: no iced and no tokio, so it is unit-testable
//! on any platform.

use std::collections::HashSet;

use crate::config::{DesktopItem, Desktops};
use crate::ipc::proto::StateSnapshot;

/// Configured desktops plus the hysteresis radius they were built with.
#[derive(Debug, Clone)]
pub struct DesktopSet {
    items: Vec<DesktopItem>,
    active_radius: f64,
    output: Option<String>,
}

/// One desktop as the bar's left zone renders it.
#[derive(Debug, Clone, PartialEq)]
pub struct DesktopView {
    pub index: usize,
    pub label: String,
    pub active: bool,
    pub occupied: usize,
    pub apps: Vec<String>,
}

/// Everything the left zone needs for one feed snapshot.
#[derive(Debug, Clone, PartialEq)]
pub struct DesktopState {
    pub active: Option<usize>,
    pub views: Vec<DesktopView>,
    pub title: Option<String>,
    pub focused_app: Option<String>,
}

impl DesktopSet {
    pub fn from_config(config: &Desktops) -> Self {
        Self {
            items: config.items.clone(),
            active_radius: config.active_radius,
            output: None,
        }
    }

    /// Track the camera of `name`'s output. `"auto"` and an empty name keep
    /// the top-level camera.
    pub fn with_output(mut self, name: &str) -> Self {
        self.output = (!name.is_empty() && name != "auto").then(|| name.to_owned());
        self
    }

    pub fn anchor(&self, index: usize) -> Option<(f64, f64, f64)> {
        self.items
            .get(index)
            .map(|item| (item.x, item.y, item.zoom))
    }

    pub fn views(&self, snapshot: &StateSnapshot, prev_active: Option<usize>) -> DesktopState {
        let active = self
            .camera(snapshot)
            .and_then(|camera| self.active_index(camera, prev_active));

        let excluded = excluded_ids(snapshot);
        let mut occupied = vec![0usize; self.items.len()];
        let mut apps: Vec<Vec<String>> = vec![Vec::new(); self.items.len()];
        for window in &snapshot.windows {
            if window.is_widget || window.suspended || excluded.contains(&window.id) {
                continue;
            }
            let Some(index) = self.nearest(window.position) else {
                continue;
            };
            occupied[index] += 1;
            if !apps[index].contains(&window.app_id) {
                apps[index].push(window.app_id.clone());
            }
        }

        let mut views = Vec::with_capacity(self.items.len());
        for (index, item) in self.items.iter().enumerate() {
            views.push(DesktopView {
                index,
                label: item.label.clone(),
                active: active == Some(index),
                occupied: occupied[index],
                apps: std::mem::take(&mut apps[index]),
            });
        }

        let focused = snapshot.windows.iter().find(|window| window.is_focused);
        DesktopState {
            active,
            views,
            title: focused.map(|window| window.title.clone()),
            focused_app: focused.map(|window| window.app_id.clone()),
        }
    }

    /// Resolve a 1-based index, a desktop name (case-insensitive), `next` or
    /// `prev` (wrapping) to a desktop index.
    pub fn resolve_target(&self, spec: &str, active: Option<usize>) -> Option<usize> {
        if let Ok(number) = spec.parse::<usize>() {
            return (1..=self.items.len()).contains(&number).then(|| number - 1);
        }
        if spec.eq_ignore_ascii_case("next") {
            return self.step(active, 1);
        }
        if spec.eq_ignore_ascii_case("prev") {
            return self.step(active, self.items.len().saturating_sub(1));
        }
        self.items
            .iter()
            .position(|item| item.name.eq_ignore_ascii_case(spec))
    }

    fn step(&self, active: Option<usize>, delta: usize) -> Option<usize> {
        let len = self.items.len();
        if len == 0 {
            return None;
        }
        let current = active.filter(|index| *index < len).unwrap_or(0);
        Some((current + delta) % len)
    }

    fn camera(&self, snapshot: &StateSnapshot) -> Option<[f64; 2]> {
        if let Some(name) = &self.output {
            if let Some(output) = snapshot.outputs.iter().find(|output| &output.name == name) {
                return Some(output.camera);
            }
        }
        snapshot.camera
    }

    fn nearest(&self, position: [f64; 2]) -> Option<usize> {
        self.items
            .iter()
            .enumerate()
            .map(|(index, item)| (index, squared_distance(position, item)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index)
    }

    /// Nearest desktop, held back by hysteresis: the camera keeps the previous
    /// desktop until another one is closer by more than `active_radius`
    /// (squared units), and stays there while outside every desktop's radius.
    fn active_index(&self, camera: [f64; 2], prev_active: Option<usize>) -> Option<usize> {
        let index = self.nearest(camera)?;
        let radius2 = self.active_radius * self.active_radius;
        let prev = prev_active.filter(|prev| *prev < self.items.len());
        let nearest2 = squared_distance(camera, &self.items[index]);
        if nearest2 > radius2 {
            return prev;
        }
        match prev {
            Some(prev) if prev != index => {
                let prev2 = squared_distance(camera, &self.items[prev]);
                if prev2 - nearest2 > radius2 {
                    Some(index)
                } else {
                    Some(prev)
                }
            }
            _ => Some(index),
        }
    }
}

/// Window ids that never count as desktop occupancy.
fn excluded_ids(snapshot: &StateSnapshot) -> HashSet<u64> {
    let mut ids = HashSet::new();
    if let Some(fullscreen) = &snapshot.fullscreen {
        ids.insert(fullscreen.id);
    }
    ids.extend(snapshot.pinned.iter().map(|window| window.id));
    ids
}

fn squared_distance(position: [f64; 2], item: &DesktopItem) -> f64 {
    let dx = position[0] - item.x;
    let dy = position[1] - item.y;
    dx * dx + dy * dy
}

#[cfg(test)]
mod tests {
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
        let far = snap([1200.0, 0.0], vec![]);
        assert_eq!(set.views(&far, Some(0)).active, Some(0)); // 1200 > 900 -> keep
        let near = snap([1400.0, 0.0], vec![]);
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
    fn camera_far_from_every_desktop_keeps_previous() {
        let set = set_with_radius(&[(0.0, 0.0), (2000.0, 0.0)], 500.0);
        let far = snap([5000.0, 0.0], vec![]);
        assert_eq!(set.views(&far, Some(0)).active, Some(0));
        assert_eq!(set.views(&far, None).active, None);
    }
}
