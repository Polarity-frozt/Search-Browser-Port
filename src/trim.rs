//! Port of `Trim.swift`: hand back memory the app has finished with.
//!
//! macOS walks malloc's free lists (`malloc_zone_pressure_relief`); Windows
//! has the working-set trim instead. The policy is the original's: look when
//! the app goes to the background or after rules were built, and only trim
//! when the footprint has grown by a good margin since the last look.

use std::time::{SystemTime, UNIX_EPOCH};

/// Growth worth a trim. Below this, what comes back isn't worth noticing.
const MARGIN: u64 = 64 << 20;

#[derive(Debug, Default)]
pub struct Trim {
    after: u64,
}

impl Trim {
    pub fn new() -> Self {
        Trim { after: 0 }
    }

    /// Reads the footprint and trims when it has grown by a margin.
    /// Returns true when a trim happened.
    pub fn look(&mut self) -> bool {
        let now = footprint();
        if now <= self.after.saturating_add(MARGIN) {
            return false;
        }
        trim_working_set();
        self.after = footprint();
        true
    }
}

#[cfg(target_os = "windows")]
fn trim_working_set() {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> isize;
        fn SetProcessWorkingSetSize(
            process: isize,
            minimum_working_set_size: usize,
            maximum_working_set_size: usize,
        ) -> i32;
    }
    // -1 / -1: the system trims as much as it can, as Task Manager's
    // "Empty working set" does.
    unsafe {
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

#[cfg(target_os = "windows")]
fn footprint() -> u64 {
    // The same reading the process-memory port uses: one declaration.
    crate::web_process::memory_of_pid(std::process::id()).unwrap_or(0)
}

#[cfg(not(target_os = "windows"))]
fn trim_working_set() {}

#[cfg(not(target_os = "windows"))]
fn footprint() -> u64 {
    // Not the target platform; the policy still compiles for tests.
    0
}

/// When rules were built, trim a moment later (the caller schedules this).
pub fn seconds_since(epoch: u64) -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs().saturating_sub(epoch))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_look_does_not_trim_below_margin() {
        let mut trim = Trim::new();
        trim.after = u64::MAX; // pretend the last look was huge
        assert!(!trim.look());
    }

    #[test]
    fn look_is_safe_to_call() {
        let mut trim = Trim::new();
        let _ = trim.look();
    }
}
