//! Port of the geometry in `PinDrop.swift`: where in the column the hand is,
//! and which place a carried tab would land in. Fully portable.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Rect { x, y, width, height }
    }
    pub fn mid_x(&self) -> f64 {
        self.x + self.width / 2.0
    }
    pub fn mid_y(&self) -> f64 {
        self.y + self.height / 2.0
    }
    pub fn max_y(&self) -> f64 {
        self.y + self.height
    }
}

/// The half of the margin under the grid that still counts as the grid.
pub const GRID_SLACK: f64 = 5.0;
/// How far beside the column the hand may stray and still be in it.
pub const SIDE_SLACK: f64 = 10.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    Squares,
    Listed,
    Loose,
    None,
}

/// Which block a point is over: the grid's (everything above its bottom
/// edge), then the pinned rows, then the tabs. Beside the column, none.
pub fn zone(point: Point, width: f64, grid_bottom: Option<f64>, listed: Option<Rect>) -> Zone {
    if point.x < -SIDE_SLACK || point.x > width + SIDE_SLACK {
        return Zone::None;
    }
    let edge = grid_bottom.map(|b| b + GRID_SLACK).unwrap_or(0.0);
    if point.y < edge {
        return Zone::Squares;
    }
    if let Some(listed) = listed {
        if listed.height > 0.0 && point.y < listed.max_y() + 1.0 {
            return Zone::Listed;
        }
    }
    Zone::Loose
}

/// The place among the squares a point is over: the nearest of `cells`,
/// laid out for one more.
pub fn grid_slot(point: Point, cells: &[Rect]) -> usize {
    let distance = |cell: &Rect| ((cell.mid_x() - point.x).powi(2) + (cell.mid_y() - point.y).powi(2)).sqrt();
    let mut best = 0;
    let mut best_at = f64::INFINITY;
    for (index, cell) in cells.iter().enumerate() {
        let d = distance(cell);
        if d < best_at {
            best_at = d;
            best = index;
        }
    }
    best
}

/// The place among rows of `heights` (top to bottom, `gap` between) a point
/// `y` down from the first is over: before the first row whose middle it is
/// above. `ghost`: the line already opened, at its place and height.
pub fn row_slot(y: f64, heights: &[f64], gap: f64, ghost: Option<(usize, f64)>) -> usize {
    let mut top = 0.0;
    for (index, height) in heights.iter().enumerate() {
        if let Some((at, gheight)) = ghost {
            if at == index {
                if y < top + gheight {
                    return index;
                }
                top += gheight + gap;
            }
        }
        if y < top + height / 2.0 {
            return index;
        }
        top += height + gap;
    }
    heights.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zones_go_grid_then_listed_then_tabs() {
        let listed = Rect::new(0.0, 200.0, 250.0, 100.0);
        assert_eq!(zone(Point { x: 10.0, y: 50.0 }, 250.0, Some(100.0), Some(listed)), Zone::Squares);
        assert_eq!(zone(Point { x: 10.0, y: 150.0 }, 250.0, Some(100.0), Some(listed)), Zone::Listed);
        assert_eq!(zone(Point { x: 10.0, y: 320.0 }, 250.0, Some(100.0), Some(listed)), Zone::Loose);
        assert_eq!(zone(Point { x: 10.0, y: 50.0 }, 250.0, None, None), Zone::Loose);
    }

    #[test]
    fn beside_the_column_is_none() {
        assert_eq!(zone(Point { x: -30.0, y: 0.0 }, 250.0, Some(10.0), None), Zone::None);
        assert_eq!(zone(Point { x: 280.0, y: 0.0 }, 250.0, Some(10.0), None), Zone::None);
        assert_eq!(zone(Point { x: 255.0, y: 0.0 }, 250.0, Some(10.0), None), Zone::Squares);
    }

    #[test]
    fn slack_under_the_grid_still_counts() {
        assert_eq!(zone(Point { x: 0.0, y: 103.0 }, 250.0, Some(100.0), None), Zone::Squares);
        assert_eq!(zone(Point { x: 0.0, y: 106.0 }, 250.0, Some(100.0), None), Zone::Loose);
    }

    #[test]
    fn nearest_cell_wins() {
        let cells = [
            Rect::new(0.0, 0.0, 34.0, 34.0),
            Rect::new(40.0, 0.0, 34.0, 34.0),
            Rect::new(80.0, 0.0, 34.0, 34.0),
        ];
        assert_eq!(grid_slot(Point { x: 17.0, y: 17.0 }, &cells), 0);
        assert_eq!(grid_slot(Point { x: 78.0, y: 5.0 }, &cells), 2);
        assert_eq!(grid_slot(Point { x: 500.0, y: 500.0 }, &[]), 0);
    }

    #[test]
    fn row_slots_use_middles() {
        let heights = [30.0, 30.0, 30.0];
        assert_eq!(row_slot(5.0, &heights, 2.0, None), 0);
        assert_eq!(row_slot(20.0, &heights, 2.0, None), 1);
        assert_eq!(row_slot(100.0, &heights, 2.0, None), 3);
    }

    #[test]
    fn a_ghost_line_shifts_what_comes_after() {
        let heights = [30.0, 30.0];
        // Ghost at place 0, 30 high: the hand on it keeps 0.
        assert_eq!(row_slot(10.0, &heights, 2.0, Some((0, 30.0))), 0);
        // Below it, the next row is measured after the ghost.
        assert_eq!(row_slot(48.0, &heights, 2.0, Some((0, 30.0))), 1);
    }
}
