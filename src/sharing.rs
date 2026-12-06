//! Port of the anchor geometry in `Sharing.swift`: where the share picker
//! hangs from. The NSSharingServicePicker itself is AppKit.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    MinY,
    MaxY,
}

/// The picker's anchor: a few points in from the top-right corner, or at the
/// pointer kept inside the view. `pointer`: only while it is in the window.
pub fn anchor(
    at_pointer: bool,
    pointer: Option<(f64, f64)>,
    bounds: Bounds,
    flipped: bool,
    inset: f64,
) -> ((f64, f64), Edge) {
    let edge = if flipped { Edge::MaxY } else { Edge::MinY };
    if at_pointer {
        if let Some((x, y)) = pointer {
            let x = x.max(bounds.x + inset).min((bounds.x + inset).max(bounds.x + bounds.width - inset));
            let y = y.max(bounds.y + inset).min((bounds.y + inset).max(bounds.y + bounds.height - inset));
            return ((x, y), edge);
        }
    }
    let y = if flipped { inset } else { bounds.height - inset };
    ((bounds.width - inset, y), edge)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds() -> Bounds {
        Bounds { x: 0.0, y: 0.0, width: 800.0, height: 600.0 }
    }

    #[test]
    fn without_the_pointer_it_is_the_top_right() {
        let ((x, y), edge) = anchor(false, None, bounds(), false, 12.0);
        assert_eq!((x, y), (788.0, 588.0));
        assert_eq!(edge, Edge::MinY);
        let ((_, y), edge) = anchor(false, None, bounds(), true, 12.0);
        assert_eq!((y, edge), (12.0, Edge::MaxY));
    }

    #[test]
    fn the_pointer_is_kept_inside() {
        let ((x, y), _) = anchor(true, Some((500.0, 300.0)), bounds(), false, 12.0);
        assert_eq!((x, y), (500.0, 300.0));
        let ((x, y), _) = anchor(true, Some((-5.0, 999.0)), bounds(), false, 12.0);
        assert_eq!((x, y), (12.0, 588.0));
    }

    #[test]
    fn a_pointer_outside_the_window_falls_back_to_the_corner() {
        let ((x, y), _) = anchor(true, None, bounds(), false, 12.0);
        assert_eq!((x, y), (788.0, 588.0));
    }
}
