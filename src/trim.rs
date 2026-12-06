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
    #[repr(C)]
    struct ProcessMemoryCounters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> isize;
        fn K32GetProcessMemoryInfo(
            process: isize,
            counters: *mut ProcessMemoryCounters,
            cb: u32,
        ) -> i32;
    }

    let mut counters = ProcessMemoryCounters {
        cb: std::mem::size_of::<ProcessMemoryCounters>() as u32,
        page_fault_count: 0,
        peak_working_set_size: 0,
        working_set_size: 0,
        quota_peak_paged_pool_usage: 0,
        quota_paged_pool_usage: 0,
        quota_peak_non_paged_pool_usage: 0,
        quota_non_paged_pool_usage: 0,
        pagefile_usage: 0,
        peak_pagefile_usage: 0,
    };
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, counters.cb) };
    if ok != 0 {
        counters.working_set_size as u64
    } else {
        0
    }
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
