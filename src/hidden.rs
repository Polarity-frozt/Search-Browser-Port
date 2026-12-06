//! Port of the geometry in `Hidden.swift`: the panel of what you took off a
//! site. The SwiftUI panel is not ported.

/// The panel's width and its gap from the window's edge.
pub const WIDTH: f64 = 380.0;
pub const MARGIN: f64 = 14.0;

/// Where the panel opens: the top left when more of what was hidden sat on
/// the right of the page, so the panel isn't over the very thing a row brings
/// back; else the top right.
pub fn leading(notes: &[Option<&str>]) -> bool {
    let sides: Vec<&str> = notes
        .iter()
        .filter_map(|note| note.and_then(|n| n.split_whitespace().last()))
        .collect();
    sides.iter().filter(|s| **s == "right").count() > sides.iter().filter(|s| **s == "left").count()
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    pub leading: bool,
    pub offset: (f64, f64),
}

/// The offset from its corner, moved, with the panel still in the room:
/// across to the other edge at most, and its top never above the strip nor
/// lower than a title's height from the bottom.
pub fn kept(spot: Spot, moved: (f64, f64), room: (f64, f64), strip: f64) -> (f64, f64) {
    let across = (room.0 - WIDTH - 2.0 * MARGIN).max(0.0);
    let x = spot.offset.0 + moved.0;
    let y = spot.offset.1 + moved.1;
    let x = if spot.leading { x.max(0.0).min(across) } else { x.min(0.0).max(-across) };
    let y = y.max(-strip).min((room.1 - strip - 8.0 - 60.0).max(0.0));
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_corner_follows_where_things_were_hidden() {
        assert!(leading(&[Some("240 x 60 - top right")]));
        assert!(!leading(&[Some("240 x 60 - top left")]));
        assert!(!leading(&[None, None]));
        assert!(!leading(&[Some("top left"), Some("top right")])); // a tie
    }

    #[test]
    fn the_panel_stays_in_the_room() {
        let spot = Spot { leading: true, offset: (0.0, 0.0) };
        let room = (1000.0, 800.0);
        assert_eq!(kept(spot, (100.0, 50.0), room, 40.0), (100.0, 50.0));
        assert_eq!(kept(spot, (10_000.0, 10_000.0), room, 40.0), (592.0, 692.0));
        assert_eq!(kept(spot, (-50.0, -200.0), room, 40.0), (0.0, -40.0));
    }

    #[test]
    fn on_the_right_the_offset_is_negative() {
        let spot = Spot { leading: false, offset: (0.0, 0.0) };
        assert_eq!(kept(spot, (500.0, 0.0), (1000.0, 800.0), 40.0), (0.0, 0.0));
        assert_eq!(kept(spot, (-500.0, 0.0), (1000.0, 800.0), 40.0), (-500.0, 0.0));
        assert_eq!(kept(spot, (-5000.0, 0.0), (1000.0, 800.0), 40.0), (-592.0, 0.0));
    }
}
