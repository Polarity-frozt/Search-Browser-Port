//! Port of the clipboard rule in `ColumnMenu.swift`: what Paste and Go
//! offers. The NSMenu itself is AppKit.

/// An address on the clipboard, if that is what it holds: a link, or a name
/// with a dot and no spaces. Words to search for are not offered.
pub fn pasted(text: &str) -> Option<String> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() >= 4096 || text.chars().any(char::is_whitespace) {
        return None;
    }
    if let Some((scheme, rest)) = text.split_once("://") {
        let scheme = scheme.to_lowercase();
        let host = rest.split(['/', '?', '#']).next().unwrap_or("");
        if (scheme == "http" || scheme == "https") && !host.is_empty() {
            return Some(text.to_string());
        }
    }
    if !text.contains('.') || text.starts_with('.') || text.ends_with('.') {
        return None;
    }
    let authority = text.split(['/', '?', '#']).next().unwrap_or("");
    let host = authority.split(':').next().unwrap_or("");
    if host.contains('.') {
        Some(format!("https://{}", text))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_web_link_is_taken_as_it_is() {
        assert_eq!(pasted(" https://example.com/a?b=1 "), Some("https://example.com/a?b=1".into()));
        assert_eq!(pasted("http://localhost:3000"), Some("http://localhost:3000".into()));
    }

    #[test]
    fn a_bare_name_with_a_dot_gets_https() {
        assert_eq!(pasted("example.com/docs"), Some("https://example.com/docs".into()));
    }

    #[test]
    fn words_and_oddities_are_not_offered() {
        assert_eq!(pasted("hello world"), None);
        assert_eq!(pasted("todo"), None);
        assert_eq!(pasted(".com"), None);
        assert_eq!(pasted("com."), None);
        assert_eq!(pasted(""), None);
        assert_eq!(pasted("ftp://example.com"), None);
        assert_eq!(pasted(&"a".repeat(5000)), None);
    }
}
