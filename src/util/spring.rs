//! Fixed-step spring integrator for animations.

const STIFFNESS: f32 = 170.0;
const DAMPING: f32 = 26.0;
const SETTLE_DISTANCE: f32 = 0.5;
const SETTLE_VELOCITY: f32 = 0.5;

/// A one-dimensional spring tracking a target value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spring {
    /// Current value.
    pub value: f32,
    velocity: f32,
}

impl Spring {
    /// A spring resting at `value`.
    pub fn new(value: f32) -> Self {
        Self {
            value,
            velocity: 0.0,
        }
    }

    /// Advance by `dt` seconds; returns `true` once settled at `target`.
    pub fn step(&mut self, target: f32, dt: f32) -> bool {
        let acceleration = -STIFFNESS * (self.value - target) - DAMPING * self.velocity;
        self.velocity += acceleration * dt;
        self.value += self.velocity * dt;
        if (self.value - target).abs() < SETTLE_DISTANCE && self.velocity.abs() < SETTLE_VELOCITY {
            self.value = target;
            self.velocity = 0.0;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_converges_and_settles() {
        let mut s = Spring::new(0.0);
        let mut frames = 0;
        let mut peak = s.value;
        while !s.step(100.0, 1.0 / 60.0) && frames < 600 {
            frames += 1;
            peak = peak.max(s.value);
        }
        assert!(frames < 120);
        assert!((s.value - 100.0).abs() < 0.5);
        assert!(peak <= 101.0, "overshoot: {peak}");
    }
}
