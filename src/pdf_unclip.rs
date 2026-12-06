//! Port of the box choice in `PDFUnclip.swift`: Export as PDF on a page whose
//! content scrolls inside a box. The script itself stays in the original.

/// Whether the document itself scrolls: then it is exported as before,
/// untouched.
pub fn document_scrolls(root_scroll_height: f64, inner_height: f64) -> bool {
    root_scroll_height > inner_height + 2.0
}

/// One candidate box: its client height, scroll height and overflow-y.
#[derive(Debug, Clone, Copy)]
pub struct BoxInfo {
    pub client_height: f64,
    pub scroll_height: f64,
    pub overflow_y: &'static str,
}

/// The most overflowing scrolling box worth letting out, if any: big enough
/// to be the document, scrolling, with more hidden than any box before it.
pub fn pick_box(candidates: &[BoxInfo], viewport: f64) -> Option<usize> {
    let mut best: Option<usize> = None;
    let mut extra = 0.0;
    for (index, info) in candidates.iter().enumerate() {
        if info.client_height < viewport * 0.25 {
            continue;
        }
        let over = info.scroll_height - info.client_height;
        if over <= extra || over <= 2.0 {
            continue;
        }
        if !matches!(info.overflow_y, "auto" | "scroll" | "overlay") {
            continue;
        }
        best = Some(index);
        extra = over;
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(client: f64, scroll: f64, overflow: &'static str) -> BoxInfo {
        BoxInfo { client_height: client, scroll_height: scroll, overflow_y: overflow }
    }

    #[test]
    fn a_scrolling_document_is_left_alone() {
        assert!(document_scrolls(5000.0, 800.0));
        assert!(!document_scrolls(800.0, 800.0));
        assert!(!document_scrolls(801.0, 800.0));
        assert!(document_scrolls(803.0, 800.0));
    }

    #[test]
    fn the_most_overflowing_scroller_wins() {
        let boxes = [info(700.0, 900.0, "auto"), info(720.0, 4000.0, "scroll"), info(500.0, 9000.0, "auto")];
        assert_eq!(pick_box(&boxes, 800.0), Some(2));
        let boxes = [info(700.0, 900.0, "auto"), info(720.0, 4000.0, "scroll"), info(100.0, 9000.0, "auto")];
        assert_eq!(pick_box(&boxes, 800.0), Some(1));
    }

    #[test]
    fn small_hidden_or_non_scrolling_boxes_are_passed_over() {
        let boxes = [info(100.0, 9000.0, "auto"), info(700.0, 1600.0, "visible"), info(700.0, 701.0, "auto")];
        assert_eq!(pick_box(&boxes, 800.0), None);
    }
}
