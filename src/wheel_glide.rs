//! Port of the spring in `WheelGlide.swift`: a mouse wheel's notches, glided.
//! The NSEvent plumbing is macOS-only and not ported.

/// What WebKit moves for one line of a notch.
pub const LINE: f64 = 40.0;
/// Critically-damped spring time constant, seconds.
pub const TAU: f64 = 0.042;
pub const MIN_FRAME: f64 = 1.0 / 240.0;
/// Caps frame-drop spikes on media-heavy pages.
pub const MAX_FRAME: f64 = 1.0 / 30.0;

/// Exact closed-form critically-damped spring.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Spring {
    pub target: (f64, f64),
    pub moved: (f64, f64),
    pub velocity: (f64, f64),
    pub done: (f64, f64),
}

impl Spring {
    pub fn add(&mut self, delta: (f64, f64)) {
        for axis in 0..2 {
            let (target, moved, velocity, delta) = match axis {
                0 => (&mut self.target.0, &mut self.moved.0, &mut self.velocity.0, delta.0),
                _ => (&mut self.target.1, &mut self.moved.1, &mut self.velocity.1, delta.1),
            };
            if (*target - *moved) * delta < 0.0 {
                *target = *moved;
                *velocity = 0.0;
            }
            *target += delta;
        }
    }

    /// One frame: the rounded step to send, and whether it has settled.
    pub fn step(&mut self, raw_dt: f64) -> ((f64, f64), bool) {
        let dt = raw_dt.clamp(MIN_FRAME, MAX_FRAME);
        let w = 1.0 / TAU;
        let decay = (-w * dt).exp();

        let mut axis = |moved: &mut f64, target: f64, velocity: &mut f64| {
            let d0 = *moved - target;
            let c = *velocity + w * d0;
            *moved = target + (d0 + c * dt) * decay;
            *velocity = (*velocity - w * c * dt) * decay;
        };
        axis(&mut self.moved.0, self.target.0, &mut self.velocity.0);
        axis(&mut self.moved.1, self.target.1, &mut self.velocity.1);

        let settled = (self.target.0 - self.moved.0).abs() < 0.75
            && (self.target.1 - self.moved.1).abs() < 0.75
            && self.velocity.0.abs() < 15.0
            && self.velocity.1.abs() < 15.0;
        if settled {
            self.moved = self.target;
            self.velocity = (0.0, 0.0);
        }

        let emit = (self.moved.0.round() - self.done.0, self.moved.1.round() - self.done.1);
        self.done.0 += emit.0;
        self.done.1 += emit.1;
        (emit, settled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_glides_to_the_target_and_settles() {
        let mut spring = Spring::default();
        spring.add((0.0, 120.0));
        let mut total = 0.0;
        for _ in 0..600 {
            let ((_, dy), settled) = spring.step(1.0 / 120.0);
            total += dy;
            if settled {
                break;
            }
        }
        assert!((total - 120.0).abs() < 1e-9);
        assert_eq!(spring.moved, spring.target);
    }

    #[test]
    fn it_emits_in_small_steps_not_one_jump() {
        let mut spring = Spring::default();
        spring.add((0.0, 120.0));
        let mut total = 0.0;
        for _ in 0..30 {
            let ((_, dy), _) = spring.step(1.0 / 120.0);
            total += dy;
        }
        assert!(total > 0.0);
        assert!(total < 120.0);
    }

    #[test]
    fn an_opposite_notch_stops_the_glide_first() {
        let mut spring = Spring::default();
        spring.add((0.0, 100.0));
        spring.step(1.0 / 120.0);
        spring.add((0.0, -10.0));
        // The target never crosses the moved position in one add.
        assert!(spring.target.1 <= spring.moved.1 + 1e-9);
    }

    #[test]
    fn frame_time_is_clamped() {
        let mut a = Spring::default();
        let mut b = Spring::default();
        a.add((0.0, 100.0));
        b.add((0.0, 100.0));
        a.step(0.0); // clamped up to the minimum
        b.step(10.0); // clamped down to the maximum
        assert!(a.moved.1 > 0.0);
        assert!(b.moved.1 <= 100.0);
    }
}
