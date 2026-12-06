//! Port of the override model in `BenchSeams.swift`: a hidden probe's window
//! told it is in full screen, in or out of sight, or minimised, without
//! AppKit moving it. The Objective-C runtime swizzling is macOS-only.

/// The answers the bench puts in front of AppKit's, for one window.
#[derive(Debug, Default)]
pub struct Seams {
    /// Full screen as told, or AppKit's own (None).
    pub full_screen: Option<bool>,
    /// In sight as told.
    pub visible: Option<bool>,
    /// Minimised as told.
    pub minimized: Option<bool>,
    /// Escape presses that went on to the window itself.
    pub escapes: u32,
    /// Asks to leave or enter full screen, kept from AppKit while faked.
    pub toggles: u32,
    pub target: u64,
}

impl Seams {
    pub fn style_mask_full_screen(&self, window: u64, appkit: bool) -> bool {
        if window == self.target {
            if let Some(on) = self.full_screen {
                return on;
            }
        }
        appkit
    }

    pub fn occlusion_visible(&self, window: u64, appkit: bool) -> bool {
        if window == self.target {
            if let Some(on) = self.visible {
                return on;
            }
        }
        appkit
    }

    pub fn miniaturized(&self, window: u64, appkit: bool) -> bool {
        if window == self.target {
            if let Some(on) = self.minimized {
                return on;
            }
        }
        appkit
    }

    /// An Escape key-down reached the window: counted for the target.
    pub fn escape(&mut self, window: u64) {
        if window == self.target {
            self.escapes += 1;
        }
    }

    /// A full-screen toggle was asked for: true when kept from AppKit.
    pub fn toggle_full_screen(&mut self, window: u64) -> bool {
        if window == self.target && self.full_screen.is_some() {
            self.toggles += 1;
            true
        } else {
            false
        }
    }

    /// The window answered by AppKit again.
    pub fn restore(&mut self, window: u64) {
        if self.target == window {
            self.target = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn told_values_win_for_the_target_only() {
        let seams = Seams { target: 7, full_screen: Some(true), visible: Some(false), ..Default::default() };
        assert!(seams.style_mask_full_screen(7, false));
        assert!(seams.style_mask_full_screen(8, true));
        assert!(!seams.style_mask_full_screen(8, false));
        assert!(!seams.occlusion_visible(7, true));
        assert!(seams.occlusion_visible(8, true));
        assert!(seams.miniaturized(7, true)); // not told: AppKit's
    }

    #[test]
    fn escapes_and_toggles_are_counted_and_kept() {
        let mut seams = Seams { target: 7, full_screen: Some(true), ..Default::default() };
        seams.escape(7);
        assert_eq!(seams.escapes, 1);
        assert!(seams.toggle_full_screen(7));
        assert_eq!(seams.toggles, 1);
        assert!(!seams.toggle_full_screen(8));
    }

    #[test]
    fn restored_windows_are_appkits_again() {
        let mut seams = Seams { target: 7, full_screen: Some(false), ..Default::default() };
        seams.restore(7);
        assert!(seams.style_mask_full_screen(7, true));
    }
}
