//! Port of `MenuImages.swift`: whether a menu item draws its image.
//!
//! The original is an AppKit extension for macOS 27's
//! `preferredImageVisibility`; there is no Windows counterpart for a menu
//! item, so the documented rule is ported as a pure function instead.

/// Whether the menu draws its image: it has one, and, from macOS 27, it
/// asked for it to show.
pub fn draws_image(has_image: bool, prefers_visible: bool, macos_27_or_later: bool) -> bool {
    if !has_image {
        return false;
    }
    if macos_27_or_later {
        prefers_visible
    } else {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn before_mac27_any_image_draws() {
        assert!(draws_image(true, false, false));
        assert!(!draws_image(false, true, false));
    }

    #[test]
    fn from_mac27_only_when_asked() {
        assert!(!draws_image(true, false, true));
        assert!(draws_image(true, true, true));
    }
}
