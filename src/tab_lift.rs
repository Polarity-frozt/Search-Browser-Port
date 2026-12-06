//! Port of the geometry in `TabLift.swift`: the small window that follows the
//! hand with a carried tab's icon and title. The NSPanel itself is AppKit.

/// The panel's margin, with room for the tab's shadow.
pub const MARGIN: f64 = 24.0;
/// The pointer's place on the tab, from the panel's top left corner.
pub const HOLD: (f64, f64) = (MARGIN + 30.0, MARGIN + 15.0);

/// Where the panel goes for a pointer at `point` (AppKit's y-up space), with
/// a panel `panel_height` tall.
pub fn panel_origin(point: (f64, f64), panel_height: f64) -> (f64, f64) {
    (point.0 - HOLD.0, point.1 + HOLD.1 - panel_height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pointer_sits_on_the_tab_of_the_panel() {
        let height = 30.0 + MARGIN * 2.0;
        let (x, y) = panel_origin((100.0, 200.0), height);
        assert_eq!(x, 100.0 - HOLD.0);
        assert_eq!(y, 200.0 + HOLD.1 - height);
    }
}
