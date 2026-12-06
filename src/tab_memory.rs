//! Port of the logic in `TabMemory.swift`: a tab's memory shown in place of
//! its title once the pointer has rested on it. The SwiftUI modifier is not
//! ported.

/// Long enough not to flash while the pointer crosses a row, short enough
/// that resting on one is answered.
pub const REST: u64 = 1;

/// Whether a memory read is worth making at all: a web tab, awake, built.
/// Asking for a sleeping page's web view would wake it just to measure it.
pub fn should_read(is_web: bool, asleep: bool, built: bool) -> bool {
    is_web && !asleep && built
}

/// Whether the rest has lasted long enough, with the setting on.
pub fn due(resting_since: Option<u64>, now: u64, enabled: bool) -> bool {
    match resting_since {
        Some(since) => enabled && now.saturating_sub(since) >= REST,
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_awake_web_tabs_are_measured() {
        assert!(should_read(true, false, true));
        assert!(!should_read(true, true, true));
        assert!(!should_read(true, false, false));
        assert!(!should_read(false, false, true));
    }

    #[test]
    fn resting_must_last_a_second() {
        assert!(!due(Some(10), 10, true));
        assert!(due(Some(10), 11, true));
        assert!(!due(Some(10), 11, false));
        assert!(!due(None, 100, true));
    }
}
