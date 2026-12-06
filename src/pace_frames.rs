//! Port of the timing helpers in `PaceFrames.swift`: display frames timed in
//! a window that is drawn but never seen, test runs only. The display link
//! and run-loop observers are macOS-only.

/// The percentile as the bench writes it: rounded to a tenth, indexed by
/// `Int((count - 1) * p + 0.5)` of the sorted values.
pub fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let at = ((sorted.len() - 1) as f64 * p + 0.5) as usize;
    (sorted[at.min(sorted.len() - 1)] * 10.0).round() / 10.0
}

/// The gaps between display frames, in milliseconds, sorted.
pub fn gaps(ticks: &[f64]) -> Vec<f64> {
    let mut gaps: Vec<f64> = ticks.windows(2).map(|w| (w[1] - w[0]) * 1000.0).collect();
    gaps.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    gaps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentiles_are_rounded_tenths() {
        let xs = [1.0, 2.0, 3.0, 4.0];
        assert_eq!(percentile(&xs, 0.5), 3.0); // index Int(3*0.5+0.5)=2
        assert_eq!(percentile(&xs, 1.0), 4.0);
        assert_eq!(percentile(&xs, 0.0), 1.0);
        assert_eq!(percentile(&[], 0.5), 0.0);
    }

    #[test]
    fn gaps_in_ms_sorted() {
        let ticks = [0.0, 0.016, 0.020, 0.050];
        let g = gaps(&ticks);
        assert_eq!(g.len(), 3);
        assert!((g[0] - 4.0).abs() < 1e-9);
        assert!((g[2] - 30.0).abs() < 1e-9);
    }
}
