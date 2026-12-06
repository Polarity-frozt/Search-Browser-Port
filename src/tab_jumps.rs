//! Port of `TabJumps.swift`: Previous and Next Visited Tab - a jump list of
//! the tabs you were on, walked one press at a time.

pub const LIMIT: usize = 100;

#[derive(Debug, Default)]
pub struct TabJumps {
    trail: Vec<u64>,
    /// Where the tab on screen is in the trail (-1: nowhere).
    index: isize,
}

impl TabJumps {
    pub fn new() -> Self {
        TabJumps { trail: Vec::new(), index: -1 }
    }

    pub fn trail(&self) -> &[u64] {
        &self.trail
    }

    pub fn index(&self) -> isize {
        self.index
    }

    /// A tab gone to. One reached by `step` is already where the trail is,
    /// and changes nothing.
    pub fn visit(&mut self, id: u64) {
        if self.index >= 0 && self.trail.get(self.index as usize) == Some(&id) {
            return;
        }
        let keep = if self.index >= 0 {
            ((self.index as usize) + 1).min(self.trail.len())
        } else {
            0
        };
        let mut trail: Vec<u64> = self.trail[..keep].iter().copied().filter(|t| *t != id).collect();
        trail.push(id);
        if trail.len() > LIMIT {
            trail.drain(..trail.len() - LIMIT);
        }
        self.trail = trail;
        self.index = self.trail.len() as isize - 1;
    }

    /// The next tab back (or ahead) that `usable` takes. A tab closed, or in
    /// another space, is passed over and kept. None at either end, and the
    /// trail stays where it was.
    pub fn step(&mut self, back: bool, usable: impl Fn(u64) -> bool) -> Option<u64> {
        let ahead: Vec<usize> = if back {
            let end = self.index.max(0) as usize;
            (0..end).rev().collect()
        } else {
            let start = (self.index + 1).max(0) as usize;
            (start..self.trail.len()).collect()
        };
        let at = ahead.into_iter().find(|at| usable(self.trail[*at]))?;
        self.index = at as isize;
        Some(self.trail[at])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visits_are_unique_and_move_to_the_end() {
        let mut jumps = TabJumps::new();
        jumps.visit(1);
        jumps.visit(2);
        jumps.visit(1);
        assert_eq!(jumps.trail(), &[2, 1]);
        assert_eq!(jumps.index(), 1);
    }

    #[test]
    fn visiting_the_current_tab_changes_nothing() {
        let mut jumps = TabJumps::new();
        jumps.visit(1);
        jumps.visit(1);
        assert_eq!(jumps.trail(), &[1]);
    }

    #[test]
    fn back_walks_further_each_press() {
        let mut jumps = TabJumps::new();
        jumps.visit(1);
        jumps.visit(2);
        jumps.visit(3);
        assert_eq!(jumps.step(true, |_| true), Some(2));
        assert_eq!(jumps.step(true, |_| true), Some(1));
        assert_eq!(jumps.step(true, |_| true), None);
        assert_eq!(jumps.index(), 0);
    }

    #[test]
    fn forward_after_back_and_a_visit_drops_the_steps_ahead() {
        let mut jumps = TabJumps::new();
        jumps.visit(1);
        jumps.visit(2);
        jumps.visit(3);
        jumps.step(true, |_| true);
        assert_eq!(jumps.step(false, |_| true), Some(3));
        jumps.step(true, |_| true);
        jumps.visit(9);
        assert_eq!(jumps.trail(), &[1, 2, 9]);
    }

    #[test]
    fn unusable_tabs_are_skipped_but_kept() {
        let mut jumps = TabJumps::new();
        jumps.visit(1);
        jumps.visit(2);
        jumps.visit(3);
        assert_eq!(jumps.step(true, |id| id != 2), Some(1));
        assert_eq!(jumps.trail(), &[1, 2, 3]);
    }

    #[test]
    fn the_trail_is_capped() {
        let mut jumps = TabJumps::new();
        for id in 0..(LIMIT as u64 + 10) {
            jumps.visit(id);
        }
        assert_eq!(jumps.trail().len(), LIMIT);
        assert_eq!(*jumps.trail().last().unwrap(), LIMIT as u64 + 9);
    }
}
