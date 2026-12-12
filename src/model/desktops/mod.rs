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
        let active = match self.camera(snapshot) {
            Some(camera) => self.active_index(camera, prev_active),
            None => prev_active.filter(|prev| *prev < self.items.len()),
        };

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
            return self.step(active, true);
        }
        if spec.eq_ignore_ascii_case("prev") {
            return self.step(active, false);
        }
        let spec = spec.to_lowercase();
        self.items
            .iter()
            .position(|item| item.name.to_lowercase() == spec)
    }

    /// `next` from no current desktop starts at 0; `prev` starts at the end.
    fn step(&self, active: Option<usize>, forward: bool) -> Option<usize> {
        let len = self.items.len();
        if len == 0 {
            return None;
        }
        match active.filter(|index| *index < len) {
            Some(current) if forward => Some((current + 1) % len),
            Some(current) => Some((current + len - 1) % len),
            None if forward => Some(0),
            None => Some(len - 1),
        }
    }

    /// Camera of the tracked output, falling back to the top-level camera.
    pub fn camera(&self, snapshot: &StateSnapshot) -> Option<[f64; 2]> {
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

    /// Nearest desktop, unless it is farther than `active_radius` from the
    /// camera: then the previous active desktop is kept.
    fn active_index(&self, camera: [f64; 2], prev_active: Option<usize>) -> Option<usize> {
        let prev = prev_active.filter(|prev| *prev < self.items.len());
        if !camera[0].is_finite() || !camera[1].is_finite() {
            return prev;
        }
        let index = self.nearest(camera)?;
        let radius2 = self.active_radius * self.active_radius;
        if squared_distance(camera, &self.items[index]) > radius2 {
            return prev;
        }
        Some(index)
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
mod tests;
