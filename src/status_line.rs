//! Port of the corner rule in `StatusLine.swift`: a link under the bubble's
//! corner gets the bubble in the other one. The WebKit relay and the view
//! are not ported.

/// Whether the bubble goes in the right corner. The pointer is asked where it
/// is once, as the link under it changes: near the page's bottom edge and
/// toward the left, the bubble moves right, out of the way.
pub fn bubble_on_right(flipped: bool, point: (f64, f64), size: (f64, f64)) -> bool {
    let from_bottom = if flipped { size.1 - point.1 } else { point.1 };
    from_bottom < 50.0 && point.0 < (size.0 * 0.6).min(640.0) + 22.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn near_the_bottom_left_moves_it_right() {
        assert!(bubble_on_right(false, (100.0, 20.0), (1200.0, 800.0)));
        assert!(!bubble_on_right(false, (100.0, 400.0), (1200.0, 800.0)));
        assert!(!bubble_on_right(false, (1000.0, 20.0), (1200.0, 800.0)));
    }

    #[test]
    fn a_flipped_view_reads_from_the_other_side() {
        // Flipped: y counts from the top, so near-bottom is a large y.
        assert!(bubble_on_right(true, (100.0, 780.0), (1200.0, 800.0)));
        assert!(!bubble_on_right(true, (100.0, 20.0), (1200.0, 800.0)));
    }

    #[test]
    fn the_corner_threshold_is_a_narrow_page_at_most_640() {
        let size = (2000.0, 800.0);
        // 0.6 * 2000 = 1200, capped at 640, + 22.
        assert!(bubble_on_right(false, (660.0, 10.0), size));
        assert!(!bubble_on_right(false, (665.0, 10.0), size));
    }
}
