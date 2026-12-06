//! Port of `CompositionReturn.swift`: Return that ends a word still being
//! composed is the input method's, not the page's.

/// A key event, as the page sees it.
#[derive(Debug, Clone, Copy)]
pub struct KeyEvent<'a> {
    pub key: &'a str,
    pub code: &'a str,
    pub key_code: u32,
    pub is_composing: bool,
}

pub fn is_return(event: &KeyEvent) -> bool {
    event.key == "Enter" || event.code == "Enter" || event.code == "NumpadEnter" || event.key_code == 13
}

/// How long a swallowed keyup still counts as the composition's, ms.
pub const RECENT: u64 = 2000;

/// Remembers the last swallowed Return, so its keyup goes too.
#[derive(Debug, Default)]
pub struct Composition {
    swallowed_at: Option<u64>,
}

impl Composition {
    pub fn new() -> Self {
        Composition::default()
    }

    /// True when the event is to be stopped: a Return that ends a composition
    /// (WebKit says keyCode 229) or one still composing.
    pub fn keydown(&mut self, event: &KeyEvent, now: u64) -> bool {
        if !is_return(event) || !(event.is_composing || event.key_code == 229) {
            self.swallowed_at = None;
            return false;
        }
        self.swallowed_at = Some(now);
        true
    }

    /// True when the matching keyup is to be stopped too.
    pub fn keyup(&mut self, event: &KeyEvent, now: u64) -> bool {
        let Some(at) = self.swallowed_at else { return false };
        if !is_return(event) {
            return false;
        }
        self.swallowed_at = None;
        now.saturating_sub(at) < RECENT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enter(key_code: u32, composing: bool) -> KeyEvent<'static> {
        KeyEvent { key: "Enter", code: "Enter", key_code, is_composing: composing }
    }

    #[test]
    fn a_composition_return_is_swallowed_with_its_keyup() {
        let mut c = Composition::new();
        assert!(c.keydown(&enter(229, false), 1000));
        assert!(c.keyup(&enter(13, false), 1100));
    }

    #[test]
    fn a_plain_return_is_the_pages() {
        let mut c = Composition::new();
        assert!(!c.keydown(&enter(13, false), 1000));
        assert!(!c.keyup(&enter(13, false), 1010));
    }

    #[test]
    fn a_stale_keyup_is_not_swallowed() {
        let mut c = Composition::new();
        c.keydown(&enter(229, false), 1000);
        assert!(!c.keyup(&enter(13, false), 1000 + RECENT));
    }

    #[test]
    fn composing_true_is_swallowed_too() {
        let mut c = Composition::new();
        assert!(c.keydown(&enter(13, true), 0));
    }

    #[test]
    fn any_other_keydown_resets() {
        let mut c = Composition::new();
        c.keydown(&enter(229, false), 0);
        let other = KeyEvent { key: "a", code: "KeyA", key_code: 65, is_composing: false };
        assert!(!c.keydown(&other, 100));
        assert!(!c.keyup(&enter(13, false), 110));
    }
}
