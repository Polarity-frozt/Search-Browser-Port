//! Port of the `SelectedAddress` logic in `GoToSelection.swift`: what a
//! selection is as a place to go. The NSDataDetector half is a documented
//! stand-in - only words that carry a scheme, localhost, or an IP are found
//! among prose.

use crate::address;
use std::collections::HashSet;

/// How long a selection told by the page stays the menu's, in seconds.
pub const FRESH: u64 = 1;

/// The address the selected words are, or the one address in them.
pub fn url_in(selection: &str) -> Option<String> {
    let text = selection.trim();
    if text.is_empty() || text.chars().count() > 2048 {
        return None;
    }
    whole(text).or_else(|| within(text))
}

/// Taken whole, as the address field takes what is typed.
fn whole(text: &str) -> Option<String> {
    let mut candidate = text.to_string();
    // An address the page wrapped: no spaces, only the break.
    if candidate.contains('\n') {
        let lines: Vec<&str> = candidate
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();
        if !lines.iter().all(|l| !l.contains(' ')) {
            return None;
        }
        candidate = lines.join("");
    }
    let candidate = trimmed(&candidate);
    if candidate.is_empty() || candidate.chars().any(char::is_whitespace) {
        return None;
    }
    web(address::url(&candidate))
}

/// The one address among the words. The original finds them with
/// NSDataDetector; here only words written with a scheme, localhost, or four
/// numbers are looked at, and a bare dotted word is left out.
fn within(text: &str) -> Option<String> {
    let mut found: Vec<String> = Vec::new();
    let mut distinct: HashSet<String> = HashSet::new();
    for word in text.split_whitespace() {
        let w = trimmed(word);
        let head = w.to_lowercase();
        let head: &str = &head[..head.find(['/', ':']).unwrap_or(head.len())];
        let parts: Vec<&str> = head.split('.').collect();
        let numbered = parts.len() == 4 && parts.iter().all(|p| p.parse::<u8>().is_ok());
        if !(w.contains("://") || head == "localhost" || numbered) {
            continue;
        }
        if let Some(url) = whole(&w) {
            distinct.insert(url.clone());
            found.push(url);
        }
    }
    if distinct.len() == 1 {
        found.into_iter().next()
    } else {
        None
    }
}

/// Quotes, brackets and sentence punctuation that prose puts around an
/// address, taken off its ends. A closing bracket stays when the address
/// opened one (en.wikipedia.org/wiki/Swift_(language)).
pub fn trimmed(text: &str) -> String {
    let pairs: &[(char, char)] = &[
        ('(', ')'),
        ('[', ']'),
        ('<', '>'),
        ('{', '}'),
        ('"', '"'),
        ('\'', '\''),
        ('\u{201C}', '\u{201D}'),
        ('\u{2018}', '\u{2019}'),
        ('\u{00AB}', '\u{00BB}'),
    ];
    let openers = ['(', '[', '<', '{', '"', '\'', '\u{201C}', '\u{2018}', '\u{00AB}'];
    let closers = [')', ']', '>', '}', '"', '\'', '\u{201D}', '\u{2019}', '\u{00BB}'];
    let mut s: Vec<char> = text.chars().collect();
    let mut changed = true;
    while changed && !s.is_empty() {
        changed = false;
        let first = *s.first().unwrap();
        let last = *s.last().unwrap();
        if let Some((_, close)) = pairs.iter().find(|(o, _)| *o == first) {
            if last == *close && s.len() > 1 {
                s.remove(0);
                s.pop();
                changed = true;
                continue;
            }
        }
        if ".,;:!?".contains(last) {
            s.pop();
            changed = true;
            continue;
        }
        if closers.contains(&last) {
            let open = pairs.iter().find(|(_, c)| *c == last).map(|(o, _)| *o);
            let opens = open.map(|o| s.iter().filter(|c| **c == o).count()).unwrap_or(0);
            let closes = s.iter().filter(|c| **c == last).count();
            let drop = match open {
                Some(o) if o == last => closes % 2 == 1,
                _ => closes > opens,
            };
            if drop {
                s.pop();
                changed = true;
                continue;
            }
        }
        if openers.contains(&first) {
            let close = pairs.iter().find(|(o, _)| *o == first).unwrap().1;
            let opens = s.iter().filter(|c| **c == first).count();
            let closes = s.iter().filter(|c| **c == close).count();
            let drop = if close == first { opens % 2 == 1 } else { opens > closes };
            if drop {
                s.remove(0);
                changed = true;
            }
        }
    }
    s.into_iter().collect()
}

/// Only an address on the web or this PC's network.
fn web(url: Option<String>) -> Option<String> {
    let url = url?;
    let rest = url.split_once("://").map(|(scheme, rest)| (scheme.to_lowercase(), rest))?;
    if !(rest.0 == "http" || rest.0 == "https") {
        return None;
    }
    let host = rest.1.split(['/', '?', '#']).next().unwrap_or("");
    if host.is_empty() {
        return None;
    }
    Some(url)
}

/// The item's name: Go to example.com/docs, cut short in the middle of a
/// long one, and without the scheme or a lone "/".
pub fn title_for(url: &str) -> String {
    let mut shown = url.to_string();
    if let Some(at) = shown.find("://") {
        shown = shown[at + 3..].to_string();
    }
    if shown.ends_with('/') && !shown[..shown.len() - 1].contains('/') {
        shown.pop();
    }
    let limit = 40;
    let chars: Vec<char> = shown.chars().collect();
    if chars.len() > limit {
        let half = limit / 2;
        shown = format!(
            "{}\u{2026}{}",
            chars[..half].iter().collect::<String>(),
            chars[chars.len() - (half - 1)..].iter().collect::<String>()
        );
    }
    format!("Go to {}", shown)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prose_punctuation_is_taken_off_the_ends() {
        assert_eq!(trimmed("example.com."), "example.com");
        assert_eq!(trimmed("\"example.com\""), "example.com");
        assert_eq!(trimmed("(see: example.com)"), "see: example.com");
        assert_eq!(trimmed("example.com,"), "example.com");
    }

    #[test]
    fn a_matched_bracket_stays() {
        assert_eq!(trimmed("en.wikipedia.org/wiki/Swift_(language)"), "en.wikipedia.org/wiki/Swift_(language)");
    }

    #[test]
    fn an_unmatched_closing_bracket_goes() {
        assert_eq!(trimmed("example.com)"), "example.com");
    }

    #[test]
    fn a_wrapped_address_is_joined() {
        assert_eq!(url_in("example.\ncom"), Some("https://example.com".into()));
    }

    #[test]
    fn one_address_among_words_is_found() {
        assert_eq!(url_in("see https://example.com/docs for more"), Some("https://example.com/docs".into()));
        assert_eq!(url_in("try localhost:3000 now"), Some("http://localhost:3000".into()));
    }

    #[test]
    fn two_addresses_give_nothing() {
        assert_eq!(url_in("a.example.com and b.example.com"), None);
    }

    #[test]
    fn never_a_mail_address_or_a_file() {
        assert_eq!(url_in("mailto:me@example.com"), None);
        assert_eq!(url_in("file:///C:/x.txt"), None);
        assert_eq!(url_in(""), None);
    }

    #[test]
    fn titles_drop_the_scheme_and_a_lone_slash() {
        assert_eq!(title_for("https://example.com/"), "Go to example.com");
        assert_eq!(title_for("https://example.com/docs"), "Go to example.com/docs");
    }

    #[test]
    fn a_long_title_is_cut_in_the_middle() {
        let long = format!("https://example.com/{}", "a".repeat(60));
        let title = title_for(&long);
        assert!(title.contains('\u{2026}'));
        assert!(title.chars().count() <= "Go to ".chars().count() + 40);
    }
}
