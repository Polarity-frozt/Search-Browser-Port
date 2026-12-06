//! Port of the metrics in `PinFolderViews.swift`: a pin folder's heading among
//! the pinned rows. The SwiftUI views are not ported.

/// Set in by each level, as a group's tabs are under its name.
pub const INDENT: f64 = 14.0;

/// A heading's height: a tab row's, or with icons only, a group heading's.
pub fn height(side_row: f64, compact: bool, compact_height: f64) -> f64 {
    if compact {
        compact_height
    } else {
        side_row
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heading_is_a_row_tall() {
        assert_eq!(height(28.0, false, 18.0), 28.0);
        assert_eq!(height(28.0, true, 18.0), 18.0);
    }
}
