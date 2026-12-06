//! Port of `KeptScroll.swift`: back to a page that keeps its own scroll
//! comes back where you left it.

/// Remembers a page's position across the back-forward cache.
#[derive(Debug, Default)]
pub struct KeptScroll {
    kept: Option<(f64, f64)>,
}

impl KeptScroll {
    pub fn new() -> Self {
        KeptScroll::default()
    }

    /// The page is going away: kept only when it comes from the cache and
    /// puts its scroll back itself.
    pub fn page_hide(&mut self, persisted: bool, manual: bool, x: f64, y: f64) {
        self.kept = if persisted && manual { Some((x, y)) } else { None };
    }

    /// The page is back: where to scroll to, if anywhere. Only a page that
    /// came back at the very top, and had a place worth keeping.
    pub fn page_show(&mut self, persisted: bool, x: f64, y: f64) -> Option<(f64, f64)> {
        let kept = self.kept.take();
        if !persisted {
            return None;
        }
        let kept = kept?;
        if kept.0 == 0.0 && kept.1 == 0.0 {
            return None;
        }
        if x == 0.0 && y == 0.0 {
            Some(kept)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_manual_page_comes_back_where_it_was() {
        let mut kept = KeptScroll::new();
        kept.page_hide(true, true, 0.0, 1009.0);
        assert_eq!(kept.page_show(true, 0.0, 0.0), Some((0.0, 1009.0)));
    }

    #[test]
    fn automatic_pages_and_fresh_loads_are_left_alone() {
        let mut kept = KeptScroll::new();
        kept.page_hide(true, false, 0.0, 1009.0);
        assert_eq!(kept.page_show(true, 0.0, 0.0), None);

        let mut kept = KeptScroll::new();
        kept.page_hide(false, true, 0.0, 1009.0);
        assert_eq!(kept.page_show(false, 0.0, 0.0), None);
    }

    #[test]
    fn a_page_that_came_back_elsewhere_is_not_touched() {
        let mut kept = KeptScroll::new();
        kept.page_hide(true, true, 0.0, 1009.0);
        assert_eq!(kept.page_show(true, 0.0, 42.0), None);
    }

    #[test]
    fn a_top_position_is_not_worth_restoring() {
        let mut kept = KeptScroll::new();
        kept.page_hide(true, true, 0.0, 0.0);
        assert_eq!(kept.page_show(true, 0.0, 0.0), None);
    }
}
