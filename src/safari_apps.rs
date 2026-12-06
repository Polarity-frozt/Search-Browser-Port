//! Port of the name matching in `SafariApps.swift`: is this extension the
//! same one already added another way? The app scanning and code signing are
//! macOS-only.
//!
//! Case is folded; diacritics and width are the original's own folding and
//! are not yet ported.

/// The words of the name an extension goes by: up to its first colon, dash,
/// bar or bracket, without a trailing "for Safari", "extension" or the like.
pub fn brand(name: &str) -> Vec<String> {
    let mut text = name.to_lowercase();
    for cut in [":", " - ", " \u{2013} ", " \u{2014} ", "|", "(", "\u{00AB}", "\u{00BB}"] {
        if let Some(at) = text.find(cut) {
            text.truncate(at);
        }
    }
    let mut words: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect();
    let filler = ["for", "safari", "chrome", "extension", "web", "browser", "app", "on"];
    while words.len() > 1 && words.last().map(|w| filler.contains(&w.as_str())).unwrap_or(false) {
        words.pop();
    }
    words
}

/// Whether two extensions' names are one extension's: one's words the start
/// of the other's, and not a short common word.
pub fn same(a: &str, b: &str) -> bool {
    let x = brand(a);
    let y = brand(b);
    if x.is_empty() || y.is_empty() {
        return false;
    }
    let (short, long) = if x.len() <= y.len() { (&x, &y) } else { (&y, &x) };
    if long[..short.len()] != short[..] {
        return false;
    }
    short == long || short.join("").chars().count() >= 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brand_cuts_at_separators_and_drops_filler() {
        assert_eq!(brand("Grammarly: AI Writing Assistant"), vec!["grammarly"]);
        assert_eq!(brand("Dark Reader - Dark Mode"), vec!["dark", "reader"]);
        assert_eq!(brand("1Password for Safari"), vec!["1password"]);
        assert_eq!(brand("Some (Thing)"), vec!["some"]);
    }

    #[test]
    fn the_same_extension_by_different_store_names() {
        assert!(same("Grammarly for Safari", "Grammarly: AI Writing Assistant and Grammar Checker App"));
        assert!(same("Dark Reader", "Dark Reader - Dark Mode"));
        assert!(!same("Dark Reader", "Dark Mode"));
        assert!(!same("", "x"));
    }

    #[test]
    fn short_overlaps_are_not_enough() {
        // "ad" is a prefix of "adblock" but too short to mean one extension.
        assert!(!same("Ad", "AdBlock"));
        assert!(same("AdBlock", "AdBlock Plus"));
        // The original's rule takes "uBlock" for the start of "uBlock Origin".
        assert!(same("uBlock Origin", "uBlock"));
    }
}
