//! Port of the limit in `LoadTurns.swift`: pages out of sight load a few at
//! a time. The view/turn bookkeeping is WebKit-specific and not ported.

/// How many pages out of sight load at once: half the PC's processors, from
/// two to eight; or the `load.turns` setting when set.
pub fn at(processors: usize, set: i64) -> usize {
    if set > 0 {
        set as usize
    } else {
        (processors / 2).clamp(2, 8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_the_processors_between_two_and_eight() {
        assert_eq!(at(12, 0), 6);
        assert_eq!(at(4, 0), 2);
        assert_eq!(at(2, 0), 2);
        assert_eq!(at(32, 0), 8);
    }

    #[test]
    fn the_setting_wins() {
        assert_eq!(at(12, 3), 3);
    }
}
