//! Port of the geometry in `PopoverSide.swift`: where a popover hangs, its
//! arrow kept clear of the popover's corners. The NSPopover plumbing is
//! AppKit and not ported.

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
    pub fn min_x(&self) -> f64 {
        self.x
    }
    pub fn max_x(&self) -> f64 {
        self.x + self.width
    }
    pub fn min_y(&self) -> f64 {
        self.y
    }
    pub fn max_y(&self) -> f64 {
        self.y + self.height
    }
    pub fn mid_x(&self) -> f64 {
        self.x + self.width / 2.0
    }
    pub fn mid_y(&self) -> f64 {
        self.y + self.height / 2.0
    }
    pub fn contains(&self, point: (f64, f64)) -> bool {
        point.0 >= self.min_x() && point.0 <= self.max_x() && point.1 >= self.min_y() && point.1 <= self.max_y()
    }
    pub fn intersects(&self, other: &Rect) -> bool {
        self.min_x() < other.max_x()
            && other.min_x() < self.max_x()
            && self.min_y() < other.max_y()
            && other.min_y() < self.max_y()
    }
    pub fn offset_by(&self, dx: f64, dy: f64) -> Rect {
        Rect { x: self.x + dx, y: self.y + dy, ..*self }
    }
}

/// Nearer than this, from the edge of the screen to the arrow, the arrow
/// meets the popover's corner.
pub const CLEARANCE: f64 = 52.0;

/// A popover asked for beside its button hung above or under it instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turn {
    None,
    Above,
    Under,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub turn: Turn,
    /// How far to move the point it hangs from, in screen points, y up.
    pub dx: f64,
    pub dy: f64,
}

/// How far to move an arrow pointing at `middle` so it stands at least
/// `CLEARANCE` inside `low..high`. Zero when it is clear already, or the
/// screen is too small to be clear of both ends.
pub fn shift(middle: f64, low: f64, high: f64) -> f64 {
    if high - low < 2.0 * CLEARANCE {
        return 0.0;
    }
    middle.clamp(low + CLEARANCE, high - CLEARANCE) - middle
}

/// Where a popover hangs from `frame`, on a screen whose usable part is
/// `room`: on a side of it (`beside`), or above or under it.
pub fn placement_of(frame: Rect, room: Rect, beside: bool) -> Placement {
    let across = Placement { turn: Turn::None, dx: shift(frame.mid_x(), room.min_x(), room.max_x()), dy: 0.0 };
    if !beside {
        return across;
    }
    let up = shift(frame.mid_y(), room.min_y(), room.max_y());
    // Moved no further than the button's own edge, the arrow still points at
    // the button.
    if up.abs() <= frame.height / 2.0 {
        return Placement { turn: Turn::None, dx: 0.0, dy: up };
    }
    Placement { turn: if up > 0.0 { Turn::Above } else { Turn::Under }, dx: across.dx, dy: 0.0 }
}

/// Whether an arrow moved by `dx, dy` has left the size it pointed at.
pub fn strays(moved: (f64, f64), from: (f64, f64)) -> bool {
    moved.0.abs() > from.0 / 2.0 || moved.1.abs() > from.1 / 2.0
}

/// The move cut down so the arrow still points at the size it hangs from.
pub fn kept(moved: (f64, f64), on: (f64, f64)) -> (f64, f64) {
    (
        moved.0.clamp(-on.0 / 2.0, on.0 / 2.0),
        moved.1.clamp(-on.1 / 2.0, on.1 / 2.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room() -> Rect {
        Rect::new(0.0, 0.0, 1920.0, 1040.0)
    }

    #[test]
    fn shift_keeps_the_arrow_clear_or_gives_zero() {
        assert_eq!(shift(960.0, 0.0, 1920.0), 0.0);
        assert_eq!(shift(10.0, 0.0, 1920.0), 42.0);
        assert_eq!(shift(1910.0, 0.0, 1920.0), -42.0);
        // A screen too small for both clearances: no move.
        assert_eq!(shift(50.0, 0.0, 100.0), 0.0);
    }

    #[test]
    fn beside_a_button_the_arrow_may_turn_the_popover() {
        let frame = Rect::new(0.0, 10.0, 26.0, 26.0);
        let placed = placement_of(frame, room(), true);
        assert_eq!(placed.turn, Turn::Above);
        // Under it when the button is at the top.
        let frame = Rect::new(0.0, 1010.0, 26.0, 26.0);
        assert_eq!(placement_of(frame, room(), true).turn, Turn::Under);
        // Clear of the screen's foot: no turn, and no sideways nudge either.
        let frame = Rect::new(10.0, 500.0, 26.0, 26.0);
        let placed = placement_of(frame, room(), true);
        assert_eq!(placed.turn, Turn::None);
        assert_eq!(placed.dx, 0.0);
    }

    #[test]
    fn above_or_under_only_moves_across() {
        let frame = Rect::new(0.0, 10.0, 26.0, 26.0);
        let placed = placement_of(frame, room(), false);
        assert_eq!((placed.turn, placed.dx, placed.dy), (Turn::None, 39.0, 0.0));
    }

    #[test]
    fn strays_and_kept_bound_to_the_button() {
        assert!(strays((29.0, 0.0), (26.0, 26.0)));
        assert!(!strays((13.0, 10.0), (26.0, 26.0)));
        assert_eq!(kept((29.0, -100.0), (26.0, 26.0)), (13.0, -13.0));
    }
}
