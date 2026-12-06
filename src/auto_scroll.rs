//! Port of the logic in `AutoScroll.swift`: scrolling with the middle
//! button. The page script stays page-side; its rules and its speed curve
//! are ported here.

/// Settings - Scroll with the middle button.
pub const DEFAULT_ON: bool = false;

/// For a page already up when it is turned off.
pub const OFF: &str = "window.__searchAutoScrollOff = true;";

/// The middle button.
pub const MIDDLE: i32 = 1;

/// Whether a press of `button` on `target` starts scrolling: the middle
/// button, on, and not on something that has its own use for it.
pub fn starts(button: i32, off: bool, target_is_control: bool) -> bool {
    button == MIDDLE && !off && !target_is_control
}

/// How far a mark scrolls each frame, from the pointer's distance: nothing
/// within the dead zone, then faster the further away it is, at most 60.
pub fn speed(delta: f64) -> f64 {
    let a = delta.abs() - 12.0;
    if a > 0.0 {
        delta.signum() * (a / 10.0).powf(1.4).min(60.0)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_middle_button_starts_it() {
        assert!(starts(MIDDLE, false, false));
        assert!(!starts(MIDDLE, true, false));
        assert!(!starts(MIDDLE, false, true));
        assert!(!starts(0, false, false));
        assert!(!starts(2, false, false));
    }

    #[test]
    fn the_dead_zone_does_not_move() {
        assert_eq!(speed(0.0), 0.0);
        assert_eq!(speed(8.0), 0.0);
        assert_eq!(speed(-12.0), 0.0);
    }

    #[test]
    fn speed_grows_with_distance_and_changes_sign() {
        assert!(speed(30.0) > speed(20.0));
        assert!(speed(-30.0) < 0.0);
        assert_eq!(speed(30.0), -speed(-30.0));
        assert!(speed(10_000.0) <= 60.0);
    }
}
