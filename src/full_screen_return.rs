//! Port of the window rules in `FullScreenReturn.swift`: coming back to a
//! full-screen video's window. The AppKit notifications are not ported.

/// The least time between two landings that bring the video back, seconds.
pub const GAP: f64 = 0.3;

/// The window to bring back to, or None to leave things as they are:
/// `left`, the window key as the app was left, if it still holds a page in
/// full screen, is still on screen, isn't already key - and the app wasn't
/// brought back by a click.
pub fn returning(
    left: Option<u64>,
    key: Option<u64>,
    clicked: bool,
    visible: bool,
    fills: impl Fn(u64) -> bool,
) -> Option<u64> {
    if clicked {
        return None;
    }
    let left = left?;
    if Some(left) == key || !visible || !fills(left) {
        return None;
    }
    Some(left)
}

/// The window to go to on landing on a browser's window: `front` must hold
/// a page in full screen, be on screen and not key already; and the landing
/// must not be a click, the window not one kept beside the video, and the
/// last such return at least `gap` ago.
pub fn landing(
    front: Option<u64>,
    key: Option<u64>,
    clicked: bool,
    keeps_window: bool,
    since_last: f64,
    visible: bool,
    fills: impl Fn(u64) -> bool,
) -> Option<u64> {
    if keeps_window || since_last < GAP {
        return None;
    }
    returning(front, key, clicked, visible, fills)
}

/// Whether the event in hand is a mouse-down in the window, just now: a
/// click made it key. One left over from long ago is no click.
pub fn mouse_down(is_mouse_down_event: bool, same_window: bool, age: f64) -> bool {
    is_mouse_down_event && same_window && age < 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fills_full(id: u64) -> bool {
        id == 10
    }

    #[test]
    fn returns_only_to_a_visible_non_key_full_screen_window() {
        assert_eq!(returning(Some(10), Some(2), false, true, fills_full), Some(10));
        assert_eq!(returning(Some(10), Some(10), false, true, fills_full), None);
        assert_eq!(returning(Some(10), Some(2), true, true, fills_full), None);
        assert_eq!(returning(Some(10), Some(2), false, false, fills_full), None);
        assert_eq!(returning(Some(3), Some(2), false, true, fills_full), None);
        assert_eq!(returning(None, Some(2), false, true, fills_full), None);
    }

    #[test]
    fn landing_adds_the_kept_window_and_gap_rules() {
        assert_eq!(landing(Some(10), Some(2), false, false, 1.0, true, fills_full), Some(10));
        assert_eq!(landing(Some(10), Some(2), false, true, 1.0, true, fills_full), None);
        assert_eq!(landing(Some(10), Some(2), false, false, 0.1, true, fills_full), None);
    }

    #[test]
    fn a_stale_mouse_down_is_no_click() {
        assert!(mouse_down(true, true, 0.2));
        assert!(!mouse_down(true, true, 5.0));
        assert!(!mouse_down(true, false, 0.2));
        assert!(!mouse_down(false, true, 0.2));
    }
}
