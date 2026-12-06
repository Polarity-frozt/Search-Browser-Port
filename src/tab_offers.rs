//! Port of the placement logic in `TabOffers.swift`: the list under the
//! tab's address field. The NSPanel itself is AppKit and not ported.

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
    pub fn max_y(&self) -> f64 {
        self.y + self.height
    }
}

/// As wide as the field and the card's margin either side, within reason.
pub fn offer_width(field_width: f64) -> f64 {
    (field_width + 24.0).max(320.0).min(460.0)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    pub x: f64,
    pub y: f64,
    /// Under the address, or over it for a tab too near the bottom.
    pub above: bool,
}

/// Where the list goes: under the field, lined up with the tab's edge,
/// kept on the screen, and over it when there is no room below.
pub fn place(spot: Rect, size: (f64, f64), screen: Rect) -> Placed {
    let mut x = spot.x - 20.0;
    let mut y = spot.y + 2.0 - size.1;
    let mut above = false;
    x = x.max(screen.x + 8.0).min(screen.x + screen.width - size.0 - 8.0);
    if y < screen.y + 8.0 {
        above = true;
        y = spot.max_y() - 2.0;
        y = y.min(screen.y + screen.height - size.1 - 8.0);
    }
    Placed { x, y, above }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn width_is_clamped() {
        assert_eq!(offer_width(100.0), 320.0);
        assert_eq!(offer_width(300.0), 324.0);
        assert_eq!(offer_width(1000.0), 460.0);
    }

    #[test]
    fn the_list_hangs_below_the_field() {
        let spot = Rect::new(500.0, 300.0, 400.0, 24.0);
        let placed = place(spot, (400.0, 200.0), Rect::new(0.0, 0.0, 1920.0, 1080.0));
        assert_eq!(placed.above, false);
        assert_eq!(placed.x, 480.0);
        assert_eq!(placed.y, 102.0);
    }

    #[test]
    fn near_the_bottom_it_flips_above() {
        let spot = Rect::new(500.0, 100.0, 400.0, 24.0);
        let placed = place(spot, (400.0, 200.0), Rect::new(0.0, 0.0, 1920.0, 1080.0));
        assert!(placed.above);
        assert_eq!(placed.y, 122.0);
    }

    #[test]
    fn it_stays_on_the_screen() {
        let spot = Rect::new(10.0, 300.0, 100.0, 24.0);
        let placed = place(spot, (400.0, 200.0), Rect::new(0.0, 0.0, 1920.0, 1080.0));
        assert_eq!(placed.x, 8.0);
        let spot = Rect::new(1900.0, 300.0, 100.0, 24.0);
        let placed = place(spot, (400.0, 200.0), Rect::new(0.0, 0.0, 1920.0, 1080.0));
        assert_eq!(placed.x, 1512.0);
    }
}
