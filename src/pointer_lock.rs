//! Port of the rules in `PointerLock.swift`: a page asking for the pointer,
//! as browser games do to turn the mouse into a camera.

/// How long the pill stays up once the pointer is taken, seconds.
pub const SHOWN: f64 = 3.0;

/// The pill's words.
pub const WORDS: &str = "Press Esc to show your pointer";

/// Granted as Safari grants it: to the tab in front only, never to a coding
/// agent's tab, and only right after a real click or key in that page.
pub fn may_grant(front: bool, agent: bool, trusted_input_recently: bool) -> bool {
    front && !agent && trusted_input_recently
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_front_non_agent_and_real_input() {
        assert!(may_grant(true, false, true));
        assert!(!may_grant(false, false, true));
        assert!(!may_grant(true, true, true));
        assert!(!may_grant(true, false, false));
    }
}
