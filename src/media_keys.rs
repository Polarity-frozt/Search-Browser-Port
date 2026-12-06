//! Port of the `MediaKeysKeeper` rules in `MediaKeys.swift`: which quiet tab
//! keeps the media keys. The script that mutes pages is not ported.

/// How long a tab that played sound has to be quiet.
pub const WAIT: u64 = 10;

#[derive(Debug, Default)]
pub struct MediaKeysKeeper {
    /// Whether the app is active.
    pub active: bool,
    /// Whether a paused tab keeps the keys even in the background.
    pub keeps_in_background: bool,
    /// The tab paused last.
    last: Option<u32>,
    /// Its ten seconds ran out with the app in front: it kept the keys.
    pub keeping: bool,
}

impl MediaKeysKeeper {
    pub fn new() -> Self {
        MediaKeysKeeper { active: true, ..Default::default() }
    }

    /// A tab's sound stopped. The tab that kept the keys before, if another,
    /// is handed back to give them up now.
    pub fn paused(&mut self, tab: u32) -> Option<u32> {
        let before = if self.keeping && self.last != Some(tab) { self.last } else { None };
        self.last = Some(tab);
        self.keeping = false;
        before
    }

    /// A tab's sound started again: whatever it kept, it plays now.
    pub fn played(&mut self, tab: u32) {
        if self.last == Some(tab) {
            self.keeping = false;
        }
    }

    /// A tab's ten seconds ran out: true to hand the keys back now, false
    /// when it is the one paused last and the app is in front, or when
    /// keeping the keys on a paused tab is turned on.
    pub fn hands_back(&mut self, tab: u32) -> bool {
        if self.last != Some(tab) {
            return true;
        }
        if self.active || self.keeps_in_background {
            self.keeping = true;
            return false;
        }
        true
    }

    /// The app went to the background: the tab that kept the keys, if any.
    pub fn left(&mut self) -> Option<u32> {
        if self.keeps_in_background {
            return None;
        }
        let kept = if self.keeping { self.last } else { None };
        self.keeping = false;
        kept
    }

    /// The setting changed: if turned off while in the background, hand
    /// back any tab that was kept.
    pub fn setting_changed(&mut self) -> Option<u32> {
        if self.active {
            return None;
        }
        self.left()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_front_keeps_and_background_hands_back() {
        let mut keeper = MediaKeysKeeper::new();
        assert_eq!(keeper.paused(1), None);
        assert!(!keeper.hands_back(1));
        assert!(keeper.keeping);
        keeper.active = false;
        assert_eq!(keeper.left(), Some(1));
        assert!(!keeper.keeping);
    }

    #[test]
    fn another_pause_hands_the_previous_back() {
        let mut keeper = MediaKeysKeeper::new();
        keeper.paused(1);
        keeper.hands_back(1);
        assert_eq!(keeper.paused(2), Some(1));
        assert!(!keeper.keeping);
    }

    #[test]
    fn stale_timer_hands_back() {
        let mut keeper = MediaKeysKeeper::new();
        keeper.paused(1);
        assert!(keeper.hands_back(2));
    }

    #[test]
    fn playing_clears_keeping() {
        let mut keeper = MediaKeysKeeper::new();
        keeper.paused(1);
        keeper.hands_back(1);
        keeper.played(1);
        assert!(!keeper.keeping);
    }

    #[test]
    fn background_keeping_setting_keeps_the_keys() {
        let mut keeper = MediaKeysKeeper::new();
        keeper.keeps_in_background = true;
        keeper.active = false;
        keeper.paused(1);
        assert!(!keeper.hands_back(1));
        assert_eq!(keeper.left(), None);
    }
}
