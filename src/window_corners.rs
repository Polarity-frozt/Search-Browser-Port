//! Port of `WindowCorners.swift`: the window's corners squared while the
//! column is folded away. Setting a window radius is AppKit-only; the rule
//! and the walk are ported.

/// Too small to see, and not zero, which reads as the system's default.
pub const FLAT: f64 = 0.01;
/// About as long as the column takes to go or come, seconds.
pub const DURATION: f64 = 0.18;

/// Whether the window's own corners are square.
pub fn square_corners(
    square_folded: bool,
    sidebar: bool,
    is_popup: bool,
    full_screen: bool,
    folded: bool,
    folding_away: bool,
) -> bool {
    square_folded && sidebar && !is_popup && !full_screen && (folded || folding_away)
}

/// The radius to walk to: the flat one when square, the window's own otherwise.
pub fn target(square: bool, natural: f64) -> f64 {
    if square {
        FLAT
    } else {
        natural
    }
}

/// Ease out: most of the way at once, as the column moves.
pub fn eased(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// The radius at a moment of the walk.
pub fn radius_at(start: f64, target: f64, t: f64) -> f64 {
    start + (target - start) * eased(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corners_square_only_with_the_folded_column_in_a_real_window() {
        assert!(square_corners(true, true, false, false, true, false));
        assert!(square_corners(true, true, false, false, false, true));
        assert!(!square_corners(false, true, false, false, true, false));
        assert!(!square_corners(true, false, false, false, true, false));
        assert!(!square_corners(true, true, true, false, true, false));
        assert!(!square_corners(true, true, false, true, true, false));
        assert!(!square_corners(true, true, false, false, false, false));
    }

    #[test]
    fn the_walk_eases_out_and_lands_exactly() {
        assert_eq!(eased(0.0), 0.0);
        assert_eq!(eased(1.0), 1.0);
        assert!(eased(0.5) > 0.5);
        assert!((radius_at(10.0, 0.01, 1.0) - 0.01).abs() < 1e-9);
        assert_eq!(radius_at(10.0, 0.01, 0.0), 10.0);
    }

    #[test]
    fn target_is_flat_only_when_square() {
        assert_eq!(target(true, 12.0), FLAT);
        assert_eq!(target(false, 12.0), 12.0);
    }
}
