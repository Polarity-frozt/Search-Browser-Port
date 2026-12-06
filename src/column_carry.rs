//! Port of the state rule in `ColumnCarry.swift`: off to another space in
//! full screen, the switch under the picture waits a turn.
//!
//! The Core Animation picture itself is macOS-only and not ported.

/// Whether the waiting switch still goes: the browser wasn't switched away
/// meanwhile.
pub fn should_go(tucked: bool, space_id: u64, before: Option<u64>) -> bool {
    !tucked && before == Some(space_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goes_only_for_the_space_it_was_set_off_from() {
        assert!(should_go(false, 3, Some(3)));
        assert!(!should_go(true, 3, Some(3)));
        assert!(!should_go(false, 4, Some(3)));
        assert!(!should_go(false, 3, None));
    }
}
