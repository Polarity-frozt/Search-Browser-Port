//! Port of `Split.swift`: tabs shown side by side, sharing one place in the
//! row. Two to four pages. Fully portable.

/// The most pages one split holds: past four side by side, each is too
/// narrow to read in most windows.
pub const MOST: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    /// Side by side, the first on the left.
    Horizontal,
    /// One above the other, the first on top.
    Vertical,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TabSplit {
    pub id: u64,
    /// In the order they are shown.
    pub tabs: Vec<u64>,
    pub axis: Axis,
    /// Each page's share of the stage, adding up to 1.
    pub sizes: Vec<f64>,
    /// The page last focused, to come back to.
    pub focused: Option<u64>,
}

impl TabSplit {
    pub fn new(id: u64, tabs: Vec<u64>, axis: Axis, sizes: Option<Vec<f64>>, focused: Option<u64>) -> Self {
        let mut split = TabSplit {
            id,
            sizes: even(tabs.len()),
            focused: focused.filter(|f| tabs.contains(f)),
            tabs,
            axis,
        };
        if let Some(sizes) = sizes {
            if sizes.len() == split.tabs.len() {
                split.sizes = clamp(&sizes);
            }
        }
        split
    }

    pub fn pair(id: u64, left: u64, right: u64, fraction: f64) -> Self {
        TabSplit::new(id, vec![left, right], Axis::Horizontal, Some(vec![fraction, 1.0 - fraction]), None)
    }

    /// The first page: the split's place in the row.
    pub fn left(&self) -> u64 {
        self.tabs[0]
    }

    /// The last page.
    pub fn right(&self) -> u64 {
        self.tabs[self.tabs.len() - 1]
    }

    /// The first page's share.
    pub fn fraction(&self) -> f64 {
        self.sizes.first().copied().unwrap_or(0.5)
    }

    pub fn set_fraction(&mut self, value: f64) {
        self.sizes = clamp(&[value, 1.0 - value]);
    }

    pub fn is_full(&self) -> bool {
        self.tabs.len() >= MOST
    }

    pub fn contains(&self, tab: u64) -> bool {
        self.tabs.contains(&tab)
    }

    /// The page beside this one: the next to its right, or, for the last,
    /// the one to its left.
    pub fn partner(&self, tab: u64) -> Option<u64> {
        let index = self.tabs.iter().position(|t| *t == tab)?;
        if self.tabs.len() <= 1 {
            return None;
        }
        if index + 1 < self.tabs.len() {
            Some(self.tabs[index + 1])
        } else {
            Some(self.tabs[index - 1])
        }
    }

    /// Whether `tab` stands before `other` (to the left, side by side).
    pub fn is_before(&self, tab: u64, other: Option<u64>) -> bool {
        match (other.and_then(|o| self.tabs.iter().position(|t| *t == o)), self.tabs.iter().position(|t| *t == tab)) {
            (Some(b), Some(a)) => a < b,
            _ => false,
        }
    }

    /// Every page but this one, in order.
    pub fn others(&self, tab: u64) -> Vec<u64> {
        self.tabs.iter().copied().filter(|t| *t != tab).collect()
    }

    pub fn replace(&mut self, old: u64, new: u64) {
        for tab in &mut self.tabs {
            if *tab == old {
                *tab = new;
            }
        }
        if self.focused == Some(old) {
            self.focused = Some(new);
        }
    }

    /// A page added beside `neighbour` (after it, or before it), or at the
    /// end. The pages are made even.
    pub fn insert(&mut self, tab: u64, neighbour: Option<u64>, before: bool) -> bool {
        if self.is_full() || self.contains(tab) {
            return false;
        }
        let at = match neighbour.and_then(|n| self.tabs.iter().position(|t| *t == n)) {
            Some(index) => if before { index } else { index + 1 },
            None => self.tabs.len(),
        };
        self.tabs.insert(at, tab);
        self.sizes = even(self.tabs.len());
        true
    }

    /// A page out of it: the others keep their order, and its share goes to
    /// them in proportion. Whether two or more are left.
    pub fn remove(&mut self, tab: u64) -> bool {
        let Some(index) = self.tabs.iter().position(|t| *t == tab) else {
            return self.tabs.len() >= 2;
        };
        self.tabs.remove(index);
        if self.sizes.len() > index {
            self.sizes.remove(index);
        }
        if self.sizes.len() != self.tabs.len() {
            self.sizes = even(self.tabs.len());
        }
        let total: f64 = self.sizes.iter().sum();
        if !self.tabs.is_empty() && total.is_finite() && total > 0.0 {
            self.sizes = clamp(&self.sizes.iter().map(|s| s / total).collect::<Vec<_>>());
        }
        if self.focused == Some(tab) {
            self.focused = None;
        }
        self.tabs.len() >= 2
    }
}

/// The narrowest share a page has: a fifth of the stage for two, a tenth
/// for three or four.
pub fn least(count: usize) -> f64 {
    if count <= 2 {
        0.2
    } else {
        0.1
    }
}

/// No page narrower than its least share; shares that add up to 1.
pub fn clamp(sizes: &[f64]) -> Vec<f64> {
    if sizes.len() == 2 {
        let first = sizes[0].min(0.8).max(0.2);
        let first = if sizes[0].is_finite() { first } else { 0.5 };
        return vec![first, 1.0 - first];
    }
    let finite: Vec<f64> = sizes.iter().map(|s| if s.is_finite() && *s > 0.0 { *s } else { 1.0 }).collect();
    let total: f64 = finite.iter().sum();
    if total <= 0.0 {
        return even(sizes.len());
    }
    let mut shares: Vec<f64> = finite.iter().map(|s| s / total).collect();
    if shares.len() <= 2 {
        return shares;
    }
    // Raise any page under its least share, taking the difference from the
    // pages above it in proportion to what they have over theirs.
    let floor = least(shares.len());
    let short: f64 = shares.iter().map(|s| (floor - s).max(0.0)).sum();
    if short <= 0.0 {
        return shares;
    }
    let spare: f64 = shares.iter().map(|s| (s - floor).max(0.0)).sum();
    shares = shares
        .iter()
        .map(|s| if *s < floor { floor } else { s - (s - floor) / spare * short })
        .collect();
    shares
}

pub fn even(count: usize) -> Vec<f64> {
    vec![1.0 / count.max(1) as f64; count]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pair_is_the_old_file_shape() {
        let split = TabSplit::pair(1, 10, 11, 0.3);
        assert_eq!(split.tabs, vec![10, 11]);
        assert_eq!(split.sizes, vec![0.3, 0.7]);
        assert_eq!(split.left(), 10);
        assert_eq!(split.right(), 11);
        assert_eq!(split.fraction(), 0.3);
    }

    #[test]
    fn two_page_clamp_keeps_both_visible() {
        let close = |a: &[f64], b: &[f64]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9);
        assert!(close(&clamp(&[0.95, 0.05]), &[0.8, 0.2]));
        assert!(close(&clamp(&[0.05, 0.95]), &[0.2, 0.8]));
        assert!(close(&clamp(&[f64::NAN, 1.0]), &[0.5, 0.5]));
    }

    #[test]
    fn many_page_clamp_raises_the_short_and_rebalances() {
        let shares = clamp(&[0.97, 0.01, 0.01, 0.01]);
        assert!((shares.iter().sum::<f64>() - 1.0).abs() < 1e-9);
        assert!(shares.iter().all(|s| *s >= 0.1 - 1e-9), "{:?}", shares);
    }

    #[test]
    fn even_shares() {
        assert_eq!(even(4), vec![0.25; 4]);
        assert_eq!(even(0), Vec::<f64>::new());
    }

    #[test]
    fn focused_must_be_in_the_split() {
        assert_eq!(TabSplit::new(1, vec![1, 2], Axis::Horizontal, None, Some(9)).focused, None);
        assert_eq!(TabSplit::new(1, vec![1, 2], Axis::Horizontal, None, Some(2)).focused, Some(2));
    }

    #[test]
    fn insert_respects_full_and_order() {
        let mut split = TabSplit::new(1, vec![1, 2], Axis::Horizontal, None, None);
        assert!(split.insert(3, Some(1), false));
        assert_eq!(split.tabs, vec![1, 3, 2]);
        assert!(split.insert(4, None, false));
        assert!(split.is_full());
        assert!(!split.insert(5, None, false));
        assert!(!split.insert(1, None, false));
    }

    #[test]
    fn remove_redistributes_and_reports_when_done() {
        let mut split = TabSplit::new(1, vec![1, 2, 3], Axis::Horizontal, Some(vec![0.5, 0.3, 0.2]), Some(2));
        assert!(split.remove(2));
        assert!((split.sizes.iter().sum::<f64>() - 1.0).abs() < 1e-9);
        assert_eq!(split.focused, None);
        assert!(!split.remove(1));
        assert_eq!(split.tabs, vec![3]);
    }

    #[test]
    fn partner_and_replace() {
        let mut split = TabSplit::new(1, vec![1, 2, 3], Axis::Horizontal, None, None);
        assert_eq!(split.partner(1), Some(2));
        assert_eq!(split.partner(3), Some(2));
        assert_eq!(split.partner(9), None);
        split.replace(2, 9);
        assert_eq!(split.tabs, vec![1, 9, 3]);
    }

    #[test]
    fn is_before_and_others() {
        let split = TabSplit::new(1, vec![1, 2, 3], Axis::Horizontal, None, None);
        assert!(split.is_before(1, Some(3)));
        assert!(!split.is_before(3, Some(1)));
        assert_eq!(split.others(2), vec![1, 3]);
    }
}
