//! Port of the height rule in `HomeGrid.swift`: how tall the grid of home
//! tiles stands under the field, nought when it isn't drawn.

/// `tiles_height`: what the tiles version stands (HomeTiles.height), asked
/// only when the tiles setting is on.
pub fn grid_height(
    home_tiles: bool,
    tiles_height: f64,
    home_grid: bool,
    blank: bool,
    typed_empty: bool,
    sites: usize,
) -> f64 {
    if home_tiles {
        return tiles_height;
    }
    if !(home_grid && blank && typed_empty) || sites == 0 {
        return 0.0;
    }
    let rows = ((sites + 3) / 4) as f64;
    rows * 50.0 + (rows - 1.0) * 8.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_of_four_tiles_is_fifty() {
        assert_eq!(grid_height(false, 0.0, true, true, true, 4), 50.0);
    }

    #[test]
    fn rows_gap_by_eight() {
        assert_eq!(grid_height(false, 0.0, true, true, true, 5), 108.0);
        assert_eq!(grid_height(false, 0.0, true, true, true, 9), 166.0);
    }

    #[test]
    fn nothing_without_the_folder_or_the_right_moment() {
        assert_eq!(grid_height(false, 0.0, true, true, true, 0), 0.0);
        assert_eq!(grid_height(false, 0.0, false, true, true, 4), 0.0);
        assert_eq!(grid_height(false, 0.0, true, false, true, 4), 0.0);
        assert_eq!(grid_height(false, 0.0, true, true, false, 4), 0.0);
    }

    #[test]
    fn the_tiles_setting_answers_with_its_own_height() {
        assert_eq!(grid_height(true, 123.0, true, false, false, 9), 123.0);
    }
}
