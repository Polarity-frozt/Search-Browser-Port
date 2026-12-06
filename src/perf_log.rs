//! Port of the bookkeeping in `PerfLog.swift`: where the main thread's time
//! goes with many tabs. The run-loop observers are not ported.

/// One pass of the main run loop over 16 ms is a hang worth keeping.
pub const LONG_MS: f64 = 16.0;

/// Passes of the main run loop, and the long ones.
#[derive(Debug, Default, PartialEq)]
pub struct PerfLog {
    pub passes: u64,
    pub busy_ms: f64,
    /// (ms since start, ms long) of every pass over `LONG_MS`.
    pub long: Vec<(f64, f64)>,
}

impl PerfLog {
    /// A pass from waking (`woke_ms` since start) to going back to sleep.
    pub fn pass(&mut self, woke_ms: f64, now_ms: f64) {
        let ms = now_ms - woke_ms;
        if ms < 0.0 {
            return;
        }
        self.passes += 1;
        self.busy_ms += ms;
        if ms > LONG_MS {
            self.long.push(((woke_ms * 1000.0).round() / 1000.0, (ms * 10.0).round() / 10.0));
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Summary {
    pub passes: usize,
    pub busy_ms: f64,
    pub longest_ms: f64,
    pub over16: usize,
    pub over50: usize,
}

/// Passes as the bench gives them, summed up.
pub fn summary(passes: &[f64]) -> Summary {
    let mut ms: Vec<f64> = passes.to_vec();
    ms.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let busy: f64 = ms.iter().sum();
    Summary {
        passes: ms.len(),
        busy_ms: (busy * 10.0).round() / 10.0,
        longest_ms: ms.last().copied().unwrap_or(0.0),
        over16: ms.iter().filter(|m| **m > 16.0).count(),
        over50: ms.iter().filter(|m| **m > 50.0).count(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_long_passes_are_kept() {
        let mut log = PerfLog::default();
        log.pass(0.0, 5.0);
        log.pass(10.0, 40.0);
        assert_eq!(log.passes, 2);
        assert_eq!(log.busy_ms, 35.0);
        assert_eq!(log.long, vec![(10.0, 30.0)]);
    }

    #[test]
    fn a_backwards_clock_is_no_pass() {
        let mut log = PerfLog::default();
        log.pass(50.0, 10.0);
        assert_eq!(log.passes, 0);
    }

    #[test]
    fn summary_sorts_counts_and_rounds() {
        let s = summary(&[60.0, 10.0, 20.0, 17.0]);
        assert_eq!(s.passes, 4);
        assert_eq!(s.busy_ms, 107.0);
        assert_eq!(s.longest_ms, 60.0);
        assert_eq!(s.over16, 3);
        assert_eq!(s.over50, 1);
        assert_eq!(summary(&[]).longest_ms, 0.0);
    }
}
