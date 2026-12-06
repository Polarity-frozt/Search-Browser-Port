//! Port of the logic in `WindowTitle.swift`: what the window is called.
//! The AppKit window handling itself is a stub - there is no NSWindow.

/// How long a quick run of title changes is settled, in seconds.
pub const SETTLE: f64 = 0.25;

/// What the window is called for a page: the name you gave the tab, else
/// the page's own, else the app's. A private tab only as one.
pub fn name(page: &str, private: bool) -> String {
    if private {
        return "Private Tab".into();
    }
    let trimmed = page.trim();
    if trimmed.is_empty() {
        "Search".into()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_tabs_are_only_that() {
        assert_eq!(name("Secret page", true), "Private Tab");
    }

    #[test]
    fn empty_pages_are_the_app() {
        assert_eq!(name("   ", false), "Search");
        assert_eq!(name(" Example ", false), "Example");
    }
}
