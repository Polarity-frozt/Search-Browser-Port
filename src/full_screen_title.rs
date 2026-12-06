//! Port of the naming rule in `FullScreenTitle.swift`: what a screen-share
//! picker shows for a full-screen video. The NSWindow handling is not
//! ported.

/// What a picker shows for the page: its title, or its site while it has
/// none, or the app's name.
pub fn label(title: Option<&str>, url_host: Option<&str>) -> String {
    let title = title.unwrap_or("").trim();
    if !title.is_empty() {
        return title.to_string();
    }
    url_host.unwrap_or("Search").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_wins() {
        assert_eq!(label(Some("  A video "), Some("youtube.com")), "A video");
    }

    #[test]
    fn without_one_the_site_then_the_app() {
        assert_eq!(label(Some("   "), Some("youtube.com")), "youtube.com");
        assert_eq!(label(None, Some("youtube.com")), "youtube.com");
        assert_eq!(label(None, None), "Search");
    }
}
