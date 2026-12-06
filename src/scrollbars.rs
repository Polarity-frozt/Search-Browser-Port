//! Port of `Scrollbars.swift`: scroll bars that fade away when nothing is
//! scrolling.
//!
//! The original swaps AppKit's `preferredScrollerStyle` implementation; there
//! is no AppKit on Windows and the style is the system's, so only the rule is
//! ported and the rest is a documented stub.

/// The style AppKit is answered with: overlay while fading is on, the
/// system's own answer otherwise.
pub fn prefers_overlay(fade: bool, original_is_overlay: bool) -> bool {
    if fade {
        true
    } else {
        original_is_overlay
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fading_forces_overlay_otherwise_the_system_decides() {
        assert!(prefers_overlay(true, false));
        assert!(!prefers_overlay(false, false));
        assert!(prefers_overlay(false, true));
    }
}
