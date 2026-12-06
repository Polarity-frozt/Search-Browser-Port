//! Port of `WheelSteps` and the wheel rules in `SpaceWheel.swift`: a mouse's
//! wheel over the tabs, read as steps between spaces. Fully portable except
//! the NSEvent types, which are plain values here.

/// Points of a smoothed wheel that make one step: about one notch.
pub const SMOOTH: f64 = 30.0;
/// A pause longer than this ends a turn of the wheel.
pub const TURN: f64 = 0.3;
/// The quickest notches step: 25 a second.
pub const PACE: f64 = 0.04;
/// Points a notch of a notched wheel moves the run of tabs.
pub const NOTCH: f64 = 24.0;

/// How far an event goes along the spaces' axis, below zero toward the next
/// space. In the bar across the top, up or down as sent. In the column, only
/// an event more sideways than up or down. A pen's pan carries the page with
/// it, as a trackpad's two fingers do; a mouse's sideways wheel goes the
/// other way round.
pub fn along(dx: f64, dy: f64, sidebar: bool, pen: bool) -> f64 {
    if !sidebar {
        return dy;
    }
    if dx.abs() <= dy.abs() {
        return 0.0;
    }
    if pen {
        dx
    } else {
        -dx
    }
}

/// An event a wheel sent, rather than a trackpad: line deltas, or point
/// deltas with no gesture phase and no glide after one.
pub fn is_wheel(precise: bool, phased: bool, momentum: bool) -> bool {
    !precise || (!phased && !momentum)
}

/// Whether an up-or-down wheel over the run of tabs across the top moves the
/// run sideways instead of bringing another space.
pub fn sideways(
    dx: f64,
    dy: f64,
    precise: bool,
    phased: bool,
    momentum: bool,
    sidebar: bool,
    overflowing: bool,
    over_run: bool,
) -> bool {
    !sidebar && overflowing && over_run && dy != 0.0 && dy.abs() > dx.abs()
        && is_wheel(precise, phased, momentum)
}

/// How far the run moves for a turn of the wheel, `dy` as sent.
pub fn run_shift(dy: f64, precise: bool) -> f64 {
    -(if precise { dy } else { dy * NOTCH })
}

/// Where the run's scroll view goes, `by` points along from `at`, held
/// between its two ends.
pub fn run_origin(at: f64, by: f64, content: f64, shown: f64) -> f64 {
    (at + by).max(0.0).min((content - shown).max(0.0))
}

/// The accumulator of one wheel or pen.
#[derive(Debug, Default)]
pub struct WheelSteps {
    gathered: f64,
    last_at: f64,
    stepped_at: f64,
    /// A pen's pan has brought its space: the rest of it is let go by.
    spent: bool,
}

impl WheelSteps {
    pub fn new() -> Self {
        WheelSteps { gathered: 0.0, last_at: f64::NEG_INFINITY, stepped_at: f64::NEG_INFINITY, spent: false }
    }

    /// One event, `along` the spaces' axis as the wheel sends it: below zero
    /// toward the next space. Answers 1 for the next space, -1 for the one
    /// before, 0 for none yet.
    pub fn feed(&mut self, along: f64, notched: bool, pen: bool, now: f64) -> i32 {
        if along == 0.0 {
            return 0;
        }
        let way: f64 = if along < 0.0 { 1.0 } else { -1.0 };
        let rested = now - self.last_at > TURN;
        if pen {
            if rested {
                self.spent = false;
                self.gathered = 0.0;
            }
            self.last_at = now;
            if self.spent {
                return 0;
            }
            if self.gathered * way < 0.0 {
                self.gathered = 0.0;
            }
            self.gathered += way * along.abs() / if notched { 1.0 } else { SMOOTH };
            if self.gathered.abs() < 1.0 - 1e-9 {
                return 0;
            }
            self.spent = true;
            self.gathered = 0.0;
            return way as i32;
        }
        // A new turn, or the wheel turned back: start counting afresh.
        if rested || self.gathered * way < 0.0 {
            self.gathered = 0.0;
        }
        self.last_at = now;
        self.gathered += if notched { way } else { way * along.abs() / SMOOTH };
        if self.gathered.abs() < 1.0 - 1e-9 {
            return 0;
        }
        // One step an event at most, and what's left over is kept for the
        // next, short of a whole one.
        self.gathered = way * (self.gathered.abs() - 1.0).min(0.99);
        if notched {
            if now - self.stepped_at < PACE {
                return 0;
            }
            self.stepped_at = now;
        }
        way as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn along_reads_the_right_axis() {
        assert_eq!(along(5.0, -3.0, false, false), -3.0);
        assert_eq!(along(5.0, -3.0, true, false), -5.0); // mouse: the other way
        assert_eq!(along(5.0, -3.0, true, true), 5.0); // pen: with the page
        assert_eq!(along(1.0, -3.0, true, false), 0.0); // mostly vertical
    }

    #[test]
    fn each_notch_is_a_step_whatever_its_size() {
        let mut steps = WheelSteps::new();
        assert_eq!(steps.feed(-3.0, true, false, 0.0), 1);
        assert_eq!(steps.feed(-9.0, true, false, 0.1), 1); // a fast spin, not three spaces
        assert_eq!(steps.feed(3.0, true, false, 0.2), -1); // turned back
    }

    #[test]
    fn notches_are_paced_but_smoothed_points_add_up() {
        let mut steps = WheelSteps::new();
        assert_eq!(steps.feed(-1.0, true, false, 0.0), 1);
        assert_eq!(steps.feed(-1.0, true, false, 0.01), 0); // too quick
        let mut smooth = WheelSteps::new();
        let mut total = 0;
        for i in 0..4 {
            total += smooth.feed(-15.0, false, false, i as f64 * 0.01);
        }
        assert_eq!(total, 2); // two events of 15 points make a step each
    }

    #[test]
    fn a_pause_drops_what_was_gathered() {
        let mut steps = WheelSteps::new();
        assert_eq!(steps.feed(-15.0, false, false, 0.0), 0);
        assert_eq!(steps.feed(-15.0, false, false, 1.0), 0); // a new turn: starts over
        assert_eq!(steps.feed(-15.0, false, false, 1.01), 1);
    }

    #[test]
    fn a_pen_brings_one_space_a_drag() {
        let mut steps = WheelSteps::new();
        assert_eq!(steps.feed(-10.0, true, true, 0.0), 1); // a notched pen event is a step
        assert_eq!(steps.feed(-10.0, true, true, 0.01), 0); // the rest of the drag
        assert_eq!(steps.feed(-10.0, true, true, 1.0), 1); // rested: a new gesture
    }

    #[test]
    fn the_run_moves_and_stays_inside() {
        assert_eq!(run_shift(-2.0, false), 48.0);
        assert_eq!(run_shift(-2.0, true), 2.0);
        assert_eq!(run_origin(0.0, 50.0, 300.0, 200.0), 50.0);
        assert_eq!(run_origin(90.0, 50.0, 300.0, 200.0), 100.0);
        assert_eq!(run_origin(10.0, -50.0, 300.0, 200.0), 0.0);
    }

    #[test]
    fn a_trackpad_stroke_is_no_wheel() {
        assert!(is_wheel(false, true, true));
        assert!(!is_wheel(true, true, false));
        assert!(is_wheel(true, false, false));
    }

    #[test]
    fn sideways_only_over_an_overflowing_top_run() {
        assert!(sideways(0.0, -5.0, false, false, false, false, true, true));
        assert!(!sideways(0.0, -5.0, false, false, false, true, true, true));
        assert!(!sideways(0.0, -5.0, false, false, false, false, false, true));
        assert!(!sideways(-9.0, -5.0, false, false, false, false, true, true));
    }
}
