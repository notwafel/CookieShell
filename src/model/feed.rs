//! Last driftwm snapshot plus online/offline state.

use crate::ipc::proto::StateSnapshot;

/// Whether the driftwm feed is connected and, if so, its latest snapshot.
// The snapshot is the hot path; boxing would allocate on every update.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Default)]
pub enum FeedState {
    #[default]
    Offline,
    Live(StateSnapshot),
}

impl FeedState {
    /// Store `snapshot`; `true` when the visible state changed.
    pub fn ingest(&mut self, snapshot: StateSnapshot) -> bool {
        match self {
            Self::Live(current) if *current == snapshot => false,
            _ => {
                *self = Self::Live(snapshot);
                true
            }
        }
    }

    pub fn snapshot(&self) -> Option<&StateSnapshot> {
        match self {
            Self::Live(snapshot) => Some(snapshot),
            Self::Offline => None,
        }
    }

    pub fn fullscreen(&self) -> Option<&crate::ipc::proto::ScreenWindow> {
        self.snapshot()?.fullscreen.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_snapshot() -> StateSnapshot {
        StateSnapshot::default()
    }

    #[test]
    fn ingest_reports_change_only_on_different_snapshot() {
        let mut f = FeedState::Offline;
        let s = sample_snapshot();
        assert!(f.ingest(s.clone()));
        assert!(!f.ingest(s));
        assert!(matches!(f, FeedState::Live(_)));
    }
}
