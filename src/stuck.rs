//! Port of the decision in `Stuck.swift`: a page process still running flat
//! out after its tab let it go is ended - but only one that spent most of
//! the time on the CPU, is still a WebKit page process, and that no other
//! view still uses.

/// Time for a healthy page to wind down after its view is gone, seconds.
pub const WAIT: u64 = 10;
/// Share of one core that counts as stuck over `WAIT`.
pub const BUSY: f64 = 0.8;

/// Whether the process should be ended.
#[derive(Debug, Clone, Copy)]
pub struct Evidence {
    /// CPU nanoseconds used over the wait.
    pub cpu_ns: u64,
    /// Still a WebKit page process.
    pub is_page: bool,
    /// Another view of the app still uses it.
    pub shared: bool,
    /// The process is the same one the view let go of (its start time).
    pub started_same: bool,
}

pub fn stuck(evidence: Evidence, wait: u64) -> bool {
    let used_secs = evidence.cpu_ns as f64 / 1e9;
    used_secs >= wait as f64 * BUSY && evidence.is_page && !evidence.shared && evidence.started_same
}

#[cfg(test)]
mod tests {
    use super::*;

    fn busy() -> Evidence {
        Evidence { cpu_ns: WAIT * 1_000_000_000, is_page: true, shared: false, started_same: true }
    }

    #[test]
    fn a_busy_unshared_page_process_is_ended() {
        assert!(stuck(busy(), WAIT));
    }

    #[test]
    fn idle_shared_foreign_or_replaced_processes_are_left_alone() {
        assert!(!stuck(Evidence { cpu_ns: 1_000_000_000, ..busy() }, WAIT));
        assert!(!stuck(Evidence { shared: true, ..busy() }, WAIT));
        assert!(!stuck(Evidence { is_page: false, ..busy() }, WAIT));
        assert!(!stuck(Evidence { started_same: false, ..busy() }, WAIT));
    }
}
