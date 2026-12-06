//! Port of `Keyword.swift`: a shortcut typed before the words - "yt cats"
//! goes straight to YouTube's search, whatever the default engine is.

use crate::engine::Engine;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keyword {
    pub id: String,
    pub keyword: String,
    pub template: String,
}

impl Keyword {
    pub fn new(id: impl Into<String>, keyword: impl Into<String>, template: impl Into<String>) -> Self {
        Keyword { id: id.into(), keyword: keyword.into(), template: template.into() }
    }

    /// What a row calls this: the site's own name, stood in for by its host.
    pub fn name(&self) -> String {
        Engine::bare_host(&self.template).unwrap_or_else(|| self.template.clone())
    }

    /// `typed` starts with this keyword, a space, and something after it.
    /// None if the keyword is unset, there's no space, the word before it
    /// doesn't match, or nothing follows.
    fn matches(&self, typed: &str) -> Option<String> {
        let word = self.keyword.trim();
        if word.is_empty() {
            return None;
        }
        let space = typed.find(' ')?;
        if !typed[..space].eq_ignore_ascii_case(word) {
            return None;
        }
        let rest = typed[space + 1..].trim();
        if rest.is_empty() {
            None
        } else {
            Some(rest.to_string())
        }
    }

    /// The first keyword in the list that `typed` names, and the words to
    /// search it with. One whose address wouldn't be saved today is passed
    /// over rather than followed.
    pub fn match_in(typed: &str, keywords: &[Keyword]) -> Option<(Keyword, String)> {
        for keyword in keywords.iter().filter(|k| accepts(&k.template)) {
            if let Some(rest) = keyword.matches(typed) {
                return Some((keyword.clone(), rest));
            }
        }
        None
    }

    /// An address a keyword may send its words to: http or https, one site
    /// whatever is searched for, and a single %s in the path, query or
    /// fragment.
    pub fn accepts(template: &str) -> bool {
        accepts(template)
    }

    /// A site's search address as typed into Settings: without its scheme,
    /// taken as https.
    pub fn address(typed: &str) -> String {
        let trimmed = typed.trim();
        let first = trimmed.chars().next();
        if trimmed.is_empty()
            || trimmed.contains("://")
            || !matches!(first, Some(c) if c.is_alphanumeric())
        {
            return trimmed.to_string();
        }
        format!("https://{}", trimmed)
    }

    /// Why `word` and `template` can't be saved alongside `keywords` yet, in
    /// a line Settings can show - or None when they can.
    pub fn problem(word: &str, template: &str, among: &[Keyword]) -> Option<String> {
        let word = word.trim();
        if word.is_empty() {
            return Some("A word to type first, like yt".into());
        }
        if word.chars().any(|c| c.is_whitespace()) {
            return Some("One word, with no spaces in it".into());
        }
        if let Some(taken) = among.iter().find(|k| k.keyword.eq_ignore_ascii_case(word)) {
            return Some(format!("{} already goes to {}", taken.keyword, taken.name()));
        }
        if !accepts(&Keyword::address(template)) {
            return Some("An http or https address with %s once, where the words go".into());
        }
        None
    }
}

const MARK: &str = "SEARCHWORDSGOHERE";

/// Port of `Keyword.accepts(_:)`.
pub fn accepts(template: &str) -> bool {
    let trimmed = template.trim();
    if !Engine::accepts(trimmed) || trimmed.matches("%s").count() != 1 {
        return false;
    }
    let with_mark = trimmed.replace("%s", MARK);
    match with_mark.split_once("://") {
        Some((_, rest)) => {
            // Path, query or fragment - anywhere after the host.
            let after_host = rest.find(|c| c == '/' || c == '?' || c == '#');
            match after_host {
                Some(at) => rest[at..].contains(MARK),
                None => false,
            }
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn yt() -> Keyword {
        Keyword::new("1", "yt", "https://www.youtube.com/results?search_query=%s")
    }

    #[test]
    fn name_uses_bare_host() {
        assert_eq!(yt().name(), "youtube.com");
    }

    #[test]
    fn matches_needs_word_space_and_rest() {
        assert_eq!(yt().matches("yt cats"), Some("cats".into()));
        assert_eq!(yt().matches("YT  cats "), Some("cats".into()));
        assert_eq!(yt().matches("ytcats"), None);
        assert_eq!(yt().matches("yt "), None);
        assert_eq!(yt().matches("xx cats"), None);
    }

    #[test]
    fn first_accepting_keyword_wins() {
        let list = vec![
            Keyword::new("0", "bad", "not-a-template"),
            yt(),
            Keyword::new("2", "yt", "https://other.example/?q=%s"),
        ];
        let (found, rest) = Keyword::match_in("yt cats", &list).unwrap();
        assert_eq!(found.template, yt().template);
        assert_eq!(rest, "cats");
        assert!(Keyword::match_in("zz cats", &list).is_none());
    }

    #[test]
    fn accepts_requires_one_placeholder_after_host() {
        assert!(accepts("https://www.youtube.com/results?search_query=%s"));
        assert!(accepts("https://example.com/path/%s"));
        assert!(!accepts("https://example.com/%s/%s"));
        assert!(!accepts("https://%s.example.com/"));
        assert!(!accepts("https://example.com/no-placeholder"));
        assert!(!accepts("ftp://example.com/?q=%s"));
    }

    #[test]
    fn address_adds_https_when_missing() {
        assert_eq!(Keyword::address(" www.youtube.com/results?search_query=%s "), "https://www.youtube.com/results?search_query=%s");
        assert_eq!(Keyword::address("https://x.y/?q=%s"), "https://x.y/?q=%s");
        assert_eq!(Keyword::address(""), "");
    }

    #[test]
    fn problem_explains_each_refusal() {
        assert!(Keyword::problem("", "https://x.y/?q=%s", &[]).unwrap().contains("word"));
        assert!(Keyword::problem("a b", "https://x.y/?q=%s", &[]).unwrap().contains("no spaces"));
        assert!(Keyword::problem("yt", "https://x.y/?q=%s", &[yt()]).unwrap().contains("already goes to"));
        assert!(Keyword::problem("zz", "nope", &[]).is_some());
        assert_eq!(Keyword::problem("zz", "https://x.y/?q=%s", &[]), None);
    }
}
