//! Lyrics view state: parsed lines, active line and the scroll spring.

use crate::util::lrc::{LrcLine, active_index};
use crate::util::spring::Spring;

/// Everything the lyrics body renders.
#[derive(Debug, Clone, PartialEq)]
pub struct LyricsState {
    /// Cache key of the track these lines belong to; `None` without a track.
    pub track: Option<String>,
    pub lines: Vec<LrcLine>,
    /// Fetch or parse failed: show `No synced lyrics`.
    pub error: bool,
    pub active: Option<usize>,
    pub offset: Spring,
    /// Spring target in lines; changes only when the active index changes.
    pub target: f32,
    /// A fetch already produced lines or an error for `track`.
    attempted: bool,
    settled: bool,
}

impl Default for LyricsState {
    fn default() -> Self {
        Self {
            track: None,
            lines: Vec::new(),
            error: false,
            active: None,
            offset: Spring::new(0.0),
            target: 0.0,
            attempted: false,
            settled: true,
        }
    }
}

impl LyricsState {
    /// Point the state at a track, clearing lyrics that belonged to the old one.
    pub fn begin(&mut self, track: Option<String>) {
        if self.track == track {
            return;
        }
        self.track = track;
        self.lines.clear();
        self.error = false;
        self.attempted = false;
        self.active = None;
        self.jump();
    }

    /// Store fetched lines and jump to the line already playing.
    pub fn set_lines(&mut self, lines: Vec<LrcLine>, position_ms: u64, offset_ms: i64) {
        self.active = active_index(&lines, position_ms, offset_ms);
        self.lines = lines;
        self.error = false;
        self.attempted = true;
        self.jump();
    }

    /// No synced lyrics for this track.
    pub fn fail(&mut self) {
        self.lines.clear();
        self.active = None;
        self.error = true;
        self.attempted = true;
        self.jump();
    }

    /// Recompute the active line after a position update.
    pub fn advance(&mut self, position_ms: u64, offset_ms: i64) {
        let active = active_index(&self.lines, position_ms, offset_ms);
        if active == self.active {
            return;
        }
        self.active = active;
        self.target = active.map_or(0.0, |index| index as f32);
        self.settled = false;
    }

    /// Advance the scroll spring one frame.
    pub fn update(&mut self, dt: f32) {
        self.settled = self.offset.step(self.target, dt);
    }

    /// Whether the last frame settled, i.e. no more frame is needed.
    pub fn settled(&self) -> bool {
        self.settled
    }

    /// Whether this track's fetch already produced lines or an error.
    pub fn attempted(&self) -> bool {
        self.attempted
    }

    /// Fractional offset in lines while the spring catches up.
    pub fn shift(&self) -> f32 {
        self.offset.value - self.target
    }

    fn jump(&mut self) {
        self.target = self.active.map_or(0.0, |index| index as f32);
        self.offset = Spring::new(self.target);
        self.settled = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines() -> Vec<LrcLine> {
        (0..4)
            .map(|index| LrcLine {
                at_ms: index * 1_000,
                text: format!("line {index}"),
            })
            .collect()
    }

    #[test]
    fn set_lines_jumps_to_the_playing_line() {
        let mut state = LyricsState::default();
        state.set_lines(lines(), 2_500, 0);
        assert_eq!(state.active, Some(2));
        assert_eq!(state.target, 2.0);
        assert_eq!(state.offset.value, 2.0);
        assert!(state.settled());
        assert_eq!(state.shift(), 0.0);
    }

    #[test]
    fn advance_animates_only_when_the_index_changes() {
        let mut state = LyricsState::default();
        state.set_lines(lines(), 1_000, 0);
        assert_eq!(state.active, Some(1));

        state.advance(1_500, 0);
        assert!(state.settled(), "same line, no frame needed");

        state.advance(2_000, 0);
        assert_eq!(state.active, Some(2));
        assert!(!state.settled());
        assert_eq!(state.shift(), -1.0, "spring starts one line behind");

        let mut frames = 0;
        while !state.settled() && frames < 600 {
            state.update(1.0 / 60.0);
            frames += 1;
        }
        assert!(frames < 120);
        assert!((state.shift()).abs() < 0.001);
    }

    #[test]
    fn offset_shifts_the_active_line_both_ways() {
        let mut state = LyricsState::default();
        state.set_lines(lines(), 1_000, 500);
        assert_eq!(state.active, Some(0));
        state.set_lines(lines(), 1_000, -500);
        assert_eq!(state.active, Some(1));
    }

    #[test]
    fn a_new_track_clears_the_old_lyrics() {
        let mut state = LyricsState::default();
        state.begin(Some("first".to_owned()));
        state.set_lines(lines(), 2_000, 0);
        state.begin(Some("first".to_owned()));
        assert_eq!(state.lines.len(), 4, "same track keeps its lines");

        state.begin(Some("second".to_owned()));
        assert!(state.lines.is_empty());
        assert_eq!(state.active, None);
        assert!(state.settled());
    }

    #[test]
    fn failure_clears_lines_and_flags_the_error() {
        let mut state = LyricsState::default();
        state.set_lines(lines(), 2_000, 0);
        state.fail();
        assert!(state.error);
        assert!(state.lines.is_empty());
        assert_eq!(state.active, None);
        assert!(state.settled());
    }

    #[test]
    fn no_track_clears_everything() {
        let mut state = LyricsState::default();
        state.begin(Some("track".to_owned()));
        state.set_lines(lines(), 2_000, 0);
        state.begin(None);
        assert_eq!(state.track, None);
        assert!(state.lines.is_empty());
        assert!(!state.error);
    }

    #[test]
    fn attempted_tracks_a_result_for_the_current_track() {
        let mut state = LyricsState::default();
        state.begin(Some("track".to_owned()));
        assert!(!state.attempted());
        state.set_lines(lines(), 0, 0);
        assert!(state.attempted());

        state.begin(Some("track".to_owned()));
        assert!(state.attempted(), "same track keeps its result");
        state.begin(Some("other".to_owned()));
        assert!(!state.attempted(), "a new track fetches again");
    }
}
