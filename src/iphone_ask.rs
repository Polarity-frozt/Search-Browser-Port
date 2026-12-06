//! Port of the state rules in `IPhoneAsk.swift`: "Want Search on your iPhone?"
//! The views are UI files.

/// The one switch for every place.
pub const ON: bool = true;
/// How many days a blank tab offers it.
pub const NEW_TAB_DAYS: u64 = 3;

/// Whether any place offers it: until the iPhone beta was asked for from any
/// place, or "Not now" was pressed in one.
pub fn open(on: bool, asked_beta: bool, dismissed: bool) -> bool {
    on && !asked_beta && !dismissed
}

/// Whether a blank tab offers it now: while open, and for the first days
/// after a blank tab first showed it.
pub fn on_new_tab(open: bool, since: Option<u64>, now: u64) -> bool {
    if !open {
        return false;
    }
    match since {
        None => true,
        Some(since) => now.saturating_sub(since) < NEW_TAB_DAYS * 86_400,
    }
}

/// The first time a blank tab shows it: the days count from here.
pub fn seen_on_new_tab(since: Option<u64>, now: u64) -> Option<u64> {
    since.or(Some(now))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_until_asked_or_dismissed() {
        assert!(open(ON, false, false));
        assert!(!open(ON, true, false));
        assert!(!open(ON, false, true));
        assert!(!open(false, false, false));
    }

    #[test]
    fn a_blank_tab_offers_it_for_three_days() {
        let day = 86_400;
        assert!(on_new_tab(true, None, 100));
        assert!(on_new_tab(true, Some(0), 2 * day));
        assert!(!on_new_tab(true, Some(0), 3 * day));
        assert!(!on_new_tab(false, None, 100));
    }

    #[test]
    fn the_first_sight_is_kept() {
        assert_eq!(seen_on_new_tab(None, 50), Some(50));
        assert_eq!(seen_on_new_tab(Some(10), 50), Some(10));
    }
}
