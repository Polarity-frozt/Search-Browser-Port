//! Port of `WebProcess.swift`: the memory a page's process holds, as
//! "183 MB".
//!
//! macOS reads `proc_pid_rusage(ri_phys_footprint)` for the WebKit process.
//! On Windows the page's process is the WebView2 process, and its working
//! set is read with `K32GetProcessMemoryInfo`.

/// A byte count as memory, the way `ByteCountFormatter(.memory)` writes it:
/// decimal units.
pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1_000.0;
    const MB: f64 = 1_000_000.0;
    const GB: f64 = 1_000_000_000.0;
    let n = bytes as f64;
    if n >= GB {
        format!("{} GB", (n / GB).round() as u64)
    } else if n >= MB {
        format!("{} MB", (n / MB).round() as u64)
    } else if n >= KB {
        format!("{} KB", (n / KB).round() as u64)
    } else {
        format!("{} bytes", bytes)
    }
}

/// The memory a process holds, or None when there is no process to ask.
#[cfg(target_os = "windows")]
pub fn memory_of_pid(pid: u32) -> Option<u64> {
    use std::ffi::c_void;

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
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        fn K32GetProcessMemoryInfo(process: *mut c_void, counters: *mut ProcessMemoryCounters, cb: u32) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }

    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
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
        let ok = K32GetProcessMemoryInfo(handle, &mut counters, counters.cb);
        CloseHandle(handle);
        if ok != 0 && counters.working_set_size > 0 {
            Some(counters.working_set_size as u64)
        } else {
            None
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn memory_of_pid(_pid: u32) -> Option<u64> {
    None
}

/// As the original: "183 MB", or None when there is nothing to say.
pub fn memory(pid: u32) -> Option<String> {
    memory_of_pid(pid).map(format_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_decimal_units() {
        assert_eq!(format_bytes(183_000_000), "183 MB");
        assert_eq!(format_bytes(1_500_000_000), "2 GB");
        assert_eq!(format_bytes(512), "512 bytes");
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn own_process_has_memory() {
        assert!(memory_of_pid(std::process::id()).unwrap() > 0);
        assert_eq!(memory_of_pid(0xFFFF_FFF0), None);
    }
}
