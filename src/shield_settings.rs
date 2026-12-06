//! Port of the add-field rules in `ShieldSettings.swift`: what a site or a
//! filter list may be added as. The SwiftUI settings page is not ported.

use std::collections::BTreeSet;

/// A site typed to pause Shield on: the normalized host, unless it is
/// already paused.
pub fn new_site(text: &str, paused: &BTreeSet<String>, normalize: impl Fn(&str) -> Option<String>) -> Option<String> {
    normalize(text).filter(|host| !paused.contains(host))
}

/// A filter list URL typed in: the subscription URL, unless it is already
/// subscribed.
pub fn new_list(text: &str, lists: &[String], subscription_url: impl Fn(&str) -> Option<String>) -> Option<String> {
    subscription_url(text).filter(|url| !lists.contains(url))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normalize(text: &str) -> Option<String> {
        let text = text.trim().to_lowercase();
        if text.contains('.') {
            Some(text)
        } else {
            None
        }
    }

    #[test]
    fn a_new_site_is_offered_once() {
        let mut paused = BTreeSet::new();
        assert_eq!(new_site(" Example.com ", &paused, normalize), Some("example.com".into()));
        paused.insert("example.com".into());
        assert_eq!(new_site("example.com", &paused, normalize), None);
        assert_eq!(new_site("nonsense", &paused, normalize), None);
    }

    #[test]
    fn a_new_list_is_offered_once() {
        let lists = vec!["https://x.y/filters.txt".to_string()];
        let sub = |text: &str| if text.starts_with("https://") { Some(text.to_string()) } else { None };
        assert_eq!(new_list("https://a.b/list.txt", &lists, sub), Some("https://a.b/list.txt".into()));
        assert_eq!(new_list("https://x.y/filters.txt", &lists, sub), None);
        assert_eq!(new_list("plain words", &lists, sub), None);
    }
}
