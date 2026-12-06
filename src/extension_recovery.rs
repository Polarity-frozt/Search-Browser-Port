//! Port of the bookkeeping in `ExtensionWorkerRecovery.swift`: passive port
//! subscriptions an extension's background worker waits on. The WebKit
//! bridge itself is not ported.

use std::collections::BTreeMap;

/// Most observers one extension may keep waiting.
pub const OBSERVER_LIMIT: usize = 4096;

/// The answer to an observer's request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Kept waiting.
    Wait,
    /// Answered now with this worker generation.
    Now(i32),
    /// Refused: invalid, or replaced.
    Refuse,
}

#[derive(Debug, Default)]
pub struct Recovery {
    generations: BTreeMap<String, i32>,
    /// Per extension, the waiting tokens.
    waiting: BTreeMap<String, BTreeMap<String, i32>>,
}

impl Recovery {
    pub fn new() -> Self {
        Recovery::default()
    }

    /// Worker-only wake does not advance it: a new page must not mistake
    /// earlier idle wakes for its own restart.
    pub fn generation(&self, id: &str) -> i32 {
        self.generations.get(id).copied().unwrap_or(0)
    }

    pub fn observe(&mut self, id: &str, generation: i32, token: &str) -> Answer {
        let current = self.generation(id);
        if token.is_empty() || token.chars().count() > 128 || generation < 0 || generation > current {
            return Answer::Refuse;
        }
        if generation < current {
            return Answer::Now(current);
        }
        self.cancel(id, token);
        let waiting = self.waiting.entry(id.to_string()).or_default();
        if waiting.len() >= OBSERVER_LIMIT {
            return Answer::Refuse;
        }
        waiting.insert(token.to_string(), generation);
        Answer::Wait
    }

    pub fn cancel(&mut self, id: &str, token: &str) {
        if let Some(waiting) = self.waiting.get_mut(id) {
            waiting.remove(token);
            if waiting.is_empty() {
                self.waiting.remove(id);
            }
        }
    }

    /// The worker restarted (or its context was replaced): the new
    /// generation, answered to everyone waiting.
    pub fn restarted(&mut self, id: &str, replacing_context: bool) -> i32 {
        let generation = self.generation(id) + i32::from(replacing_context);
        self.generations.insert(id.to_string(), generation);
        self.waiting.remove(id);
        generation
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restart_advances_and_wakes_everyone() {
        let mut recovery = Recovery::new();
        assert_eq!(recovery.observe("ext", 0, "t1"), Answer::Wait);
        assert_eq!(recovery.observe("ext", 0, "t2"), Answer::Wait);
        assert_eq!(recovery.restarted("ext", true), 1);
        // Both waiters were answered with the new generation.
        assert_eq!(recovery.observe("ext", 0, "t1"), Answer::Now(1));
    }

    #[test]
    fn worker_only_wakes_do_not_advance() {
        let mut recovery = Recovery::new();
        assert_eq!(recovery.restarted("ext", false), 0);
        assert_eq!(recovery.generation("ext"), 0);
    }

    #[test]
    fn waiting_for_a_future_generation_is_refused() {
        let mut recovery = Recovery::new();
        assert_eq!(recovery.observe("ext", 1, "t"), Answer::Refuse);
        assert_eq!(recovery.observe("ext", -1, "t"), Answer::Refuse);
        assert_eq!(recovery.observe("ext", 0, ""), Answer::Refuse);
        assert_eq!(recovery.observe("ext", 0, &"x".repeat(129)), Answer::Refuse);
    }

    #[test]
    fn a_cancel_lets_go_of_one() {
        let mut recovery = Recovery::new();
        assert_eq!(recovery.observe("ext", 0, "t"), Answer::Wait);
        recovery.cancel("ext", "t");
        assert_eq!(recovery.restarted("ext", true), 1);
    }

    #[test]
    fn the_observer_limit_holds() {
        let mut recovery = Recovery::new();
        for i in 0..OBSERVER_LIMIT {
            assert_eq!(recovery.observe("ext", 0, &i.to_string()), Answer::Wait);
        }
        assert_eq!(recovery.observe("ext", 0, "one-more"), Answer::Refuse);
    }
}
