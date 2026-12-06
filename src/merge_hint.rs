//! Port of the state behind `MergeHint.swift`: the split a drop would make.
//! The SwiftUI drawing is not ported.

/// What is being carried over what.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    pub target_id: u64,
    pub source_id: u64,
    pub browser_id: u64,
    /// The hand's half: the carried tab takes the left when true.
    pub on_left: bool,
}

/// The hint to draw for a row, if it is this row's.
pub fn shown_for<'a>(shown: Option<&'a Shown>, tab_id: u64, browser_id: u64) -> Option<&'a Shown> {
    shown.filter(|s| s.target_id == tab_id && s.browser_id == browser_id)
}

/// Each half's x offset across the row: the tab let go on keeps its place,
/// the carried one takes the other half.
pub fn half_offsets(width: f64, on_left: bool) -> (f64, f64) {
    let half = width / 2.0;
    if on_left {
        (half, 0.0)
    } else {
        (0.0, half)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown() -> Shown {
        Shown { target_id: 1, source_id: 2, browser_id: 9, on_left: true }
    }

    #[test]
    fn only_the_target_row_of_the_same_browser_shows() {
        assert!(shown_for(Some(&shown()), 1, 9).is_some());
        assert!(shown_for(Some(&shown()), 2, 9).is_none());
        assert!(shown_for(Some(&shown()), 1, 8).is_none());
        assert!(shown_for(None, 1, 9).is_none());
    }

    #[test]
    fn the_carried_half_follows_the_hand() {
        assert_eq!(half_offsets(400.0, true), (200.0, 0.0));
        assert_eq!(half_offsets(400.0, false), (0.0, 200.0));
    }
}
