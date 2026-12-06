//! Port of the key decisions in `VideoKeys.swift`: Space and the arrows on a
//! video's own controls. The page script's full text stays page-side.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    TogglePlay,
    /// Five seconds back (-5) or on (+5).
    Seek(i32),
}

/// For a page already up when it is turned off.
pub const OFF: &str = "window.__searchVideoKeysOff = true;";

/// What a keydown does, if anything. Only a media element showing the
/// browser's controls, holding the focus, no fullscreen, no modifier, and a
/// key the page left unused.
#[allow(clippy::too_many_arguments)]
pub fn handles(
    key: &str,
    shift: bool,
    ctrl: bool,
    meta: bool,
    alt: bool,
    default_prevented: bool,
    off: bool,
    is_media: bool,
    has_controls: bool,
    fullscreen: bool,
    finite_duration: bool,
) -> Option<Action> {
    if off || default_prevented || meta || ctrl || alt {
        return None;
    }
    if !is_media || !has_controls || fullscreen {
        return None;
    }
    if key == " " && !shift {
        return Some(Action::TogglePlay);
    }
    if (key == "ArrowLeft" || key == "ArrowRight") && !shift && finite_duration {
        return Some(Action::Seek(if key == "ArrowRight" { 5 } else { -5 }));
    }
    None
}

/// The next position for a seek, kept inside the video.
pub fn seek_to(current: f64, action: i32, duration: f64) -> f64 {
    (current + action as f64).max(0.0).min(duration)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base(key: &str) -> Option<Action> {
        handles(key, false, false, false, false, false, false, true, true, false, true)
    }

    #[test]
    fn space_toggles_and_arrows_seek() {
        assert_eq!(base(" "), Some(Action::TogglePlay));
        assert_eq!(base("ArrowLeft"), Some(Action::Seek(-5)));
        assert_eq!(base("ArrowRight"), Some(Action::Seek(5)));
    }

    #[test]
    fn modifiers_and_other_keys_do_nothing() {
        assert_eq!(base("Enter"), None);
        assert_eq!(base(" "), Some(Action::TogglePlay));
        assert_eq!(
            handles(" ", false, true, false, false, false, false, true, true, false, true),
            None
        );
        assert_eq!(
            handles(" ", true, false, false, false, false, false, true, true, false, true),
            None
        );
    }

    #[test]
    fn only_controlled_media_in_the_page() {
        assert_eq!(handles(" ", false, false, false, false, false, false, false, true, false, true), None);
        assert_eq!(handles(" ", false, false, false, false, false, false, true, false, false, true), None);
        assert_eq!(handles(" ", false, false, false, false, false, false, true, true, true, true), None);
        assert_eq!(handles(" ", false, false, false, false, true, false, true, true, false, true), None);
        assert_eq!(handles(" ", false, false, false, false, false, true, true, true, false, true), None);
    }

    #[test]
    fn a_live_stream_does_not_seek() {
        assert_eq!(
            handles("ArrowRight", false, false, false, false, false, false, true, true, false, false),
            None
        );
    }

    #[test]
    fn seeking_stays_inside_the_video() {
        assert_eq!(seek_to(2.0, -5, 60.0), 0.0);
        assert_eq!(seek_to(58.0, 5, 60.0), 60.0);
        assert_eq!(seek_to(10.0, 5, 60.0), 15.0);
    }
}
