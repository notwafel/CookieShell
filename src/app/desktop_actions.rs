//! Desktop switching: pure command planning plus the IPC task.

use futures::StreamExt;
use iced::Task;

use crate::app::Message;
use crate::config::Desktops;
use crate::ipc::client::{self, DriftwmClient, IpcError};
use crate::model::desktops::DesktopSet;

/// One request needed to move the camera to a desktop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cmd {
    Camera(f64, f64),
    Zoom(f64),
}

/// Canvas vs fixed mode plus the snap-back idle threshold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DesktopMode {
    pub fixed: bool,
    pub idle_ms: u64,
}

#[allow(non_upper_case_globals)]
impl DesktopMode {
    pub const Canvas: Self = Self {
        fixed: false,
        idle_ms: 800,
    };
    pub const Fixed: Self = Self {
        fixed: true,
        idle_ms: 800,
    };

    pub fn from_config(cfg: &Desktops) -> Self {
        Self {
            fixed: cfg.mode.eq_ignore_ascii_case("fixed"),
            idle_ms: cfg.idle_ms,
        }
    }
}

/// Requests that move the camera to `index`. Non-finite anchors are refused
/// before they reach `serde_json::json!`, which panics on NaN/infinity.
pub fn plan_switch(set: &DesktopSet, index: usize) -> Vec<Cmd> {
    let Some((x, y, zoom)) = set.anchor(index) else {
        return Vec::new();
    };
    if !x.is_finite() || !y.is_finite() || !zoom.is_finite() {
        tracing::warn!(
            index,
            x,
            y,
            zoom,
            "skipping desktop switch: non-finite anchor"
        );
        return Vec::new();
    }
    vec![Cmd::Camera(x, y), Cmd::Zoom(zoom)]
}

pub fn should_snap(
    mode: DesktopMode,
    snap_back: bool,
    idle_elapsed_ms: u64,
    camera_distance: f64,
    active_radius: f64,
) -> bool {
    mode.fixed && snap_back && idle_elapsed_ms >= mode.idle_ms && camera_distance > active_radius
}

pub fn switch_task(set: &DesktopSet, index: usize) -> Task<Message> {
    let cmds = plan_switch(set, index);
    if cmds.is_empty() {
        return Task::none();
    }
    let Some(path) = client::socket_path() else {
        tracing::warn!("driftwm socket path unavailable; desktop switch skipped");
        return Task::done(Message::DriftwmOffline);
    };
    Task::stream(futures::stream::once(apply(path, cmds)).filter_map(futures::future::ready))
}

async fn apply(path: std::path::PathBuf, cmds: Vec<Cmd>) -> Option<Message> {
    let client = DriftwmClient::new(path);
    for cmd in cmds {
        let result = match cmd {
            Cmd::Camera(x, y) => client.set_camera(x, y).await,
            Cmd::Zoom(zoom) => client.set_zoom(zoom).await,
        };
        if let Err(error) = result {
            return match error {
                IpcError::Remote(message) => {
                    tracing::warn!(%message, "driftwm rejected desktop switch");
                    None
                }
                error => {
                    tracing::warn!(%error, "driftwm desktop switch failed");
                    Some(Message::DriftwmOffline)
                }
            };
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::DesktopItem;

    fn set_with_zoom(items: &[(f64, f64, f64)]) -> DesktopSet {
        let items = items
            .iter()
            .enumerate()
            .map(|(i, (x, y, zoom))| DesktopItem {
                name: format!("d{i}"),
                label: (i + 1).to_string(),
                x: *x,
                y: *y,
                zoom: *zoom,
            })
            .collect();
        DesktopSet::from_config(&Desktops {
            items,
            ..Desktops::default()
        })
    }

    #[test]
    fn switch_sends_camera_and_zoom() {
        let set = set_with_zoom(&[(0.0, 0.0, 1.0), (2000.0, 0.0, 0.75)]);
        let cmds = plan_switch(&set, 1);
        assert_eq!(cmds, vec![Cmd::Camera(2000.0, 0.0), Cmd::Zoom(0.75)]);
    }

    #[test]
    fn switch_skips_non_finite_anchor() {
        let set = set_with_zoom(&[(f64::NAN, 0.0, 1.0), (0.0, 0.0, f64::INFINITY)]);
        assert!(plan_switch(&set, 0).is_empty());
        assert!(plan_switch(&set, 1).is_empty());
        assert!(plan_switch(&set, 9).is_empty());
    }

    #[test]
    fn fixed_mode_snaps_back_only_after_idle() {
        assert!(should_snap(DesktopMode::Fixed, true, 900, 1000.0, 900.0));
        assert!(!should_snap(DesktopMode::Fixed, true, 500, 1000.0, 900.0));
        assert!(!should_snap(DesktopMode::Fixed, true, 900, 300.0, 900.0));
        assert!(!should_snap(DesktopMode::Canvas, true, 900, 1000.0, 900.0));
    }

    #[test]
    fn snap_needs_snap_back_enabled() {
        assert!(!should_snap(DesktopMode::Fixed, false, 900, 1000.0, 900.0));
    }
}
