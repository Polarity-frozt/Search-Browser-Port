//! Port of `Address.swift`: what you type has to be a place. This either
//! hands back a URL or nothing - there is no search here.

/// Schemes the window can show itself.
pub const OURS: &[&str] = &["http", "https", "file", "about", "data", "search"];

fn scheme_of(text: &str) -> Option<(&str, String)> {
    let at = text.find("://")?;
    Some((&text[..at], text[at + 3..].to_string()))
}

/// An address typed for another app: written with a scheme the window can't
/// show, that some app opens. Typed by hand, so it goes to that app without
/// a question. The opener callback stands in for NSWorkspace.
pub fn other_app(typed: &str, opener: impl Fn(&str) -> Option<String>) -> Option<String> {
    let text = typed.trim();
    if text.is_empty() || text.contains(' ') {
        return None;
    }
    let (scheme, _) = scheme_of(text)?;
    let scheme = scheme.to_lowercase();
    if OURS.contains(&scheme.as_str()) || ["javascript", "blob", "search"].contains(&scheme.as_str()) {
        return None;
    }
    let mut chars = scheme.chars();
    if !chars.next().map(|c| c.is_ascii_alphabetic()).unwrap_or(false) {
        return None;
    }
    if !scheme.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')) {
        return None;
    }
    opener(text)
}

/// A file path typed: only a committed navigation checks the disk.
pub fn file(typed: &str) -> Option<String> {
    let text = typed.trim();
    let looks = (text.starts_with('/') && !text.starts_with("//")) || text.starts_with("~/");
    if !looks {
        return None;
    }
    let path = if let Some(rest) = text.strip_prefix("~/") {
        format!("{}/{}", std::env::var("USERPROFILE").unwrap_or_default(), rest)
    } else {
        text.to_string()
    };
    if std::fs::metadata(&path).map(|m| m.is_file()).unwrap_or(false) {
        Some(path)
    } else {
        None
    }
}

/// The address `typed` means, or None when it is not a place.
pub fn url(typed: &str) -> Option<String> {
    let text = typed.trim();
    if text.is_empty() || text.contains(' ') {
        return None;
    }

    // Written with a scheme, it is taken at its word.
    if let Some((scheme, _)) = scheme_of(text) {
        if !OURS.contains(&scheme.to_lowercase().as_str()) {
            return None;
        }
        return Some(text.to_string());
    }
    let lower = text.to_lowercase();
    if lower.starts_with("about:") || lower.starts_with("data:") {
        return Some(text.to_string());
    }

    // Everything else has to look like a host before it gets a scheme.
    let head: &str = &text[..text.find(['/', '?', '#']).unwrap_or(text.len())];
    if head.contains('@') {
        return None; // an email address
    }
    if head.starts_with("[::1]") {
        return Some(format!("http://{}", text));
    }
    let host = head.split(':').next().unwrap_or(head).to_lowercase();
    if !looks_like_host(&host) {
        return None;
    }

    // A local server almost never has a certificate, so https there is a
    // connection failure rather than a page.
    let local = host == "localhost"
        || host.ends_with(".localhost")
        || lan_name(&host)
        || host == "127.0.0.1"
        || host == "0.0.0.0"
        || private_range(&host);
    Some(format!("{}{}", if local { "http://" } else { "https://" }, text))
}

/// A name that only means something on a home or office network.
pub fn lan_name(host: &str) -> bool {
    ["local", "lan", "home", "home.arpa", "localdomain", "internal"]
        .iter()
        .any(|suffix| host == *suffix || host.ends_with(&format!(".{}", suffix)))
}

/// The private ranges, where Docker and many offices put their machines.
/// Four numbers and nothing more: 10.io is a website, not 10.0.0.0/8.
fn private_range(host: &str) -> bool {
    let parts: Vec<&str> = host.split('.').collect();
    let octets: Vec<u8> = parts.iter().filter_map(|p| p.parse().ok()).collect();
    if parts.len() != 4 || octets.len() != 4 {
        return false;
    }
    octets[0] == 10
        || (octets[0] == 192 && octets[1] == 168)
        || (octets[0] == 172 && (16..=31).contains(&octets[1]))
}

fn looks_like_host(host: &str) -> bool {
    if host == "localhost" {
        return true;
    }
    let numbers: Vec<&str> = host.split('.').collect();
    if numbers.len() == 4 && numbers.iter().all(|n| n.parse::<u8>().is_ok()) {
        return true;
    }
    let labels: Vec<&str> = host.split('.').collect();
    if labels.len() < 2 {
        return false;
    }
    if !labels.iter().all(|label| {
        !label.is_empty()
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    }) {
        return false;
    }
    let tld = labels[labels.len() - 1];
    tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic())
}

/// 0.0.0.0 ("every address this PC has") opened as localhost, the same server.
pub fn reachable(scheme: &str, host: &str, rest: &str) -> Option<String> {
    if host != "0.0.0.0" || !(scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")) {
        return None;
    }
    Some(format!("{}://localhost{}", scheme.to_lowercase(), rest))
}

/// An address as a row shows it: without a leading www.
pub fn without_www(address: &str) -> String {
    if address.to_lowercase().starts_with("www.") {
        address[4..].to_string()
    } else {
        address.to_string()
    }
}

/// What a tab says before the page has told us its title.
pub fn pretty(host: &str, path: &str) -> String {
    let bare = host.strip_prefix("www.").unwrap_or(host);
    if path.is_empty() || path == "/" {
        bare.to_string()
    } else {
        format!("{}{}", bare, path)
    }
}

/// An address split for editing: (scheme, rest, path, query, fragment).
fn parts(page: &str) -> Option<(String, String, String, Option<String>, Option<String>)> {
    let (scheme, rest) = scheme_of(page)?;
    let (before_fragment, fragment) = match rest.split_once('#') {
        Some((b, f)) => (b, Some(f.to_string())),
        None => (rest.as_str(), None),
    };
    let (before_query, query) = match before_fragment.split_once('?') {
        Some((b, q)) => (b, Some(q.to_string())),
        None => (before_fragment, None),
    };
    let slash = before_query.find('/').unwrap_or(before_query.len());
    let path = before_query[slash..].to_string();
    Some((scheme.to_lowercase(), before_query.to_string(), path, query, fragment))
}

/// A page's address as the field shows it for editing: the scheme is left
/// off only when the field would put that very scheme back.
pub fn editable(page: &str) -> String {
    let Some((scheme, _rest, path, query, fragment)) = parts(page) else {
        return page.to_string();
    };
    if !page.to_lowercase().starts_with(&format!("{}://", scheme)) {
        return page.to_string();
    }
    let short = page[scheme.len() + 3..].to_string();
    let mut candidates = vec![short.clone()];
    if path == "/" && query.is_none() && fragment.is_none() && short.ends_with('/') {
        candidates.insert(0, short.trim_end_matches('/').to_string());
    }
    for candidate in candidates {
        if let Some(back) = url(&candidate) {
            if back == page || format!("{}/", back) == page {
                return candidate;
            }
        }
    }
    page.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domains_get_https() {
        assert_eq!(url("example.com"), Some("https://example.com".into()));
        assert_eq!(url("sub.example.co.uk/path"), Some("https://sub.example.co.uk/path".into()));
    }

    #[test]
    fn local_things_get_http() {
        assert_eq!(url("localhost:3000"), Some("http://localhost:3000".into()));
        assert_eq!(url("10.0.0.5/x"), Some("http://10.0.0.5/x".into()));
        assert_eq!(url("192.168.1.1"), Some("http://192.168.1.1".into()));
        assert_eq!(url("printer.local"), Some("http://printer.local".into()));
        assert_eq!(url("dev.internal"), Some("http://dev.internal".into()));
        assert_eq!(url("[::1]:3000"), Some("http://[::1]:3000".into()));
    }

    #[test]
    fn ten_dot_io_is_a_website() {
        assert_eq!(url("10.io"), Some("https://10.io".into()));
    }

    #[test]
    fn words_and_emails_are_not_places() {
        assert_eq!(url("hello world"), None);
        assert_eq!(url("todo"), None);
        assert_eq!(url("me@example.com"), None);
        assert_eq!(url("   "), None);
    }

    #[test]
    fn schemes_are_taken_at_their_word_only_ours() {
        assert_eq!(url("https://x.y/z"), Some("https://x.y/z".into()));
        assert_eq!(url("file:///C:/x.txt"), Some("file:///C:/x.txt".into()));
        assert_eq!(url("mailto:a@b.c"), None);
        assert_eq!(url("about:blank"), Some("about:blank".into()));
    }

    #[test]
    fn version_numbers_are_not_hosts() {
        assert_eq!(url("1.2.3"), None);
    }

    #[test]
    fn other_app_refuses_what_we_show() {
        let opener = |u: &str| Some(u.to_string());
        assert_eq!(other_app("https://x.y/", opener), None);
        assert_eq!(other_app("javascript:alert(1)", opener), None);
        assert_eq!(other_app("slack://channel?team=1", opener), Some("slack://channel?team=1".into()));
        assert_eq!(other_app("no scheme here", opener), None);
    }

    #[test]
    fn reachable_swaps_the_wildcard_host() {
        assert_eq!(reachable("http", "0.0.0.0", ":3000/"), Some("http://localhost:3000/".into()));
        assert_eq!(reachable("http", "example.com", ""), None);
        assert_eq!(reachable("ftp", "0.0.0.0", ""), None);
    }

    #[test]
    fn editable_drops_the_scheme_when_it_comes_back() {
        assert_eq!(editable("https://example.com/"), "example.com");
        assert_eq!(editable("https://example.com/path?q=1"), "example.com/path?q=1");
        assert_eq!(editable("http://localhost:3000/"), "localhost:3000");
        assert_eq!(editable("http://example.com/"), "http://example.com/");
    }

    #[test]
    fn without_www_and_pretty_match_the_originals() {
        assert_eq!(without_www("WWW.Example.com"), "Example.com");
        assert_eq!(without_www("mail.example.com"), "mail.example.com");
        assert_eq!(pretty("www.example.com", "/"), "example.com");
        assert_eq!(pretty("example.com", "/a/b"), "example.com/a/b");
    }
}

