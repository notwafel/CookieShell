//! Playback position clock: an authoritative reading plus when it was taken.

use std::time::Instant;

use crate::services::mpris::interpolate_position;

/// The position the player reported and the instant it reported it.
///
/// Interpolation always starts from that fixed pair, so repeated ticks never
/// compound; a poll or a seek resets the clock instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MusicClock {
    base_ms: u64,
    at: Instant,
}

impl MusicClock {
    pub fn new(base_ms: u64, at: Instant) -> Self {
        Self { base_ms, at }
    }

    /// Replace the base after a poll, a seek or a status change.
    pub fn reset(&mut self, base_ms: u64, at: Instant) {
        self.base_ms = base_ms;
        self.at = at;
    }

    /// Position at `now`; paused time does not advance it.
    pub fn position(&self, playing: bool, now: Instant) -> u64 {
        interpolate_position(self.base_ms, self.at, playing, now)
    }

    /// Base reading, for tests and diagnostics.
    pub fn base_ms(&self) -> u64 {
        self.base_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn two_ticks_do_not_compound() {
        let at = Instant::now();
        let clock = MusicClock::new(10_000, at);
        assert_eq!(
            clock.position(true, at + Duration::from_millis(250)),
            10_250
        );
        assert_eq!(
            clock.position(true, at + Duration::from_millis(500)),
            10_500
        );
        assert_eq!(
            clock.position(false, at + Duration::from_millis(500)),
            10_000
        );
    }

    #[test]
    fn reset_replaces_the_base() {
        let at = Instant::now();
        let mut clock = MusicClock::new(10_000, at);
        clock.reset(42_000, at + Duration::from_secs(1));
        assert_eq!(clock.base_ms(), 42_000);
        assert_eq!(
            clock.position(true, at + Duration::from_millis(1_250)),
            42_250
        );
    }
}
