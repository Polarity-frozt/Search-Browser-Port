//! Port of `FrameZoom.swift`: a frame that loads while hidden is drawn at
//! the page's zoom once shown.

/// What Tab tells two zooms apart by: closer than that, nothing was missed.
pub const TOLERANCE: f64 = 0.004;

/// Whether a frame that started with no size needs its empty stylesheet
/// trick: a subframe, now sized, whose drawn width differs from its
/// laid-out width.
pub fn needs_restyle(is_top: bool, inner_width: f64, inner_height: f64, drawn: f64, laid: f64) -> bool {
    if is_top || inner_width == 0.0 || inner_height == 0.0 || laid == 0.0 {
        return false;
    }
    (drawn / laid - 1.0).abs() > TOLERANCE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_sized_subframe_can_miss_the_zoom() {
        assert!(needs_restyle(false, 400.0, 300.0, 200.0, 400.0));
        assert!(!needs_restyle(true, 400.0, 300.0, 200.0, 400.0));
        assert!(!needs_restyle(false, 0.0, 300.0, 200.0, 400.0));
        assert!(!needs_restyle(false, 400.0, 0.0, 200.0, 400.0));
        assert!(!needs_restyle(false, 400.0, 300.0, 0.0, 0.0));
    }

    #[test]
    fn a_rounding_difference_is_not_a_miss() {
        assert!(!needs_restyle(false, 400.0, 300.0, 400.0 * 1.001, 400.0));
        assert!(needs_restyle(false, 400.0, 300.0, 400.0 * 0.5, 400.0));
    }
}
