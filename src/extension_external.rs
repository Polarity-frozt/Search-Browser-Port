//! Port of the matching in `ExtensionExternal.swift`: a website talking to an
//! extension that lists it, by Chrome's match-pattern rules.

use std::collections::BTreeSet;

/// A page as the patterns are matched against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Url {
    pub scheme: String,
    pub host: String,
    /// As URLComponents keeps it: an explicit default port stays.
    pub port: Option<u16>,
    /// Percent-encoded.
    pub path: String,
    pub query: Option<String>,
}

impl Url {
    pub fn new(scheme: &str, host: &str) -> Self {
        Url { scheme: scheme.to_string(), host: host.to_string(), port: None, path: "/".into(), query: None }
    }
}

/// Whether the pattern lists the page. WebKit's location omits a default
/// port, uses an escaped path and query, and leaves out the fragment.
pub fn lists(pattern: &str, url: &Url) -> bool {
    let Some(separator) = pattern.find("://") else { return false };
    let after = &pattern[separator + 3..];
    let Some(path_start) = after.find('/') else { return false };
    let scheme = url.scheme.to_lowercase();
    if !(scheme == "http" || scheme == "https") {
        return false;
    }
    let hostname = url.host.to_lowercase();
    if hostname.is_empty() {
        return false;
    }
    let wanted_scheme = &pattern[..separator];
    if !(wanted_scheme == "*" || wanted_scheme == scheme) {
        return false;
    }

    let mut host = &after[..path_start];
    let default_port: u16 = if scheme == "https" { 443 } else { 80 };
    if let Some(colon) = host.rfind(':') {
        let bracket_before = host.rfind(']').map(|b| b < colon).unwrap_or(true);
        if colon > 0 && bracket_before {
            let port = &host[colon + 1..];
            if !port.is_empty() && port != "*" {
                match url.port {
                    Some(actual) if actual != default_port && port == actual.to_string() => {}
                    _ => return false,
                }
            }
            host = &host[..colon];
        }
    }
    let here = if hostname.contains(':') { format!("[{}]", hostname) } else { hostname.clone() };
    if let Some(base) = host.strip_prefix("*.") {
        if !base.contains('.') || !(here == base || here.ends_with(&format!(".{}", base))) {
            return false;
        }
    } else if host != here {
        return false;
    }

    let path = if url.path.is_empty() { "/" } else { url.path.as_str() };
    let query = match &url.query {
        Some(q) if !q.is_empty() => format!("?{}", q),
        _ => String::new(),
    };
    let target = format!("{}{}", path, query);
    let rest = &pattern[separator + 3 + path_start..];
    let glob: Vec<&str> = rest.split('*').collect();
    if glob.len() == 1 {
        return target == rest;
    }
    let prefix = glob[0];
    let suffix = glob[glob.len() - 1];
    if !target.starts_with(prefix) {
        return false;
    }
    let after_prefix = &target[prefix.len()..];
    if !after_prefix.ends_with(suffix) {
        return false;
    }
    let mut between = &after_prefix[..after_prefix.len() - suffix.len()];
    for piece in &glob[1..glob.len() - 1] {
        if piece.is_empty() {
            continue;
        }
        match between.find(piece) {
            Some(at) => between = &between[at + piece.len()..],
            None => return false,
        }
    }
    true
}

/// An http or https pattern Chrome would take: not every site (`*://*/*`),
/// no wildcard over a whole top-level domain (`*.com`), and no Google site.
pub fn allowed(pattern: &str) -> bool {
    let Some(start) = pattern.find("://") else { return false };
    let scheme = &pattern[..start];
    if !["*", "http", "https"].contains(&scheme) {
        return false;
    }
    let rest = &pattern[start + 3..];
    let host_len = rest.find('/').unwrap_or(rest.len());
    let mut host = rest[..host_len].to_lowercase();
    if !rest[host_len..].starts_with('/') {
        return false;
    }
    if let Some(colon) = host.rfind(':') {
        if !host.ends_with(']') {
            host = host[..colon].to_string();
        }
    }
    if host == "*" || host.is_empty() {
        return false;
    }
    if let Some(base) = host.strip_prefix("*.") {
        if !base.contains('.') || base.contains('*') {
            return false;
        }
    } else if host.contains('*') {
        return false;
    }
    let labels: Vec<&str> = host.split('.').collect();
    !labels[..labels.len().saturating_sub(1)].contains(&"google")
}

/// The extensions a page still needs before it can start loading.
pub fn pending_ids(url: &Url, listings: &std::collections::BTreeMap<String, Vec<String>>) -> BTreeSet<String> {
    listings
        .iter()
        .filter(|(_, patterns)| patterns.iter().any(|p| lists(p, url)))
        .map(|(id, _)| id.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page() -> Url {
        Url { path: "/docs/start".into(), query: Some("q=1".into()), ..Url::new("https", "sub.example.com") }
    }

    #[test]
    fn scheme_host_and_path_must_match() {
        assert!(lists("https://sub.example.com/docs/*", &page()));
        assert!(lists("*://*.example.com/*", &page()));
        assert!(!lists("http://sub.example.com/docs/*", &page()));
        assert!(!lists("https://other.com/*", &page()));
        assert!(!lists("https://example.com/*", &page())); // no subdomain wildcard
        assert!(!lists("https://sub.example.com/other/*", &page()));
    }

    #[test]
    fn the_query_is_part_of_the_target() {
        assert!(lists("https://sub.example.com/docs/start?q=*", &page()));
        assert!(!lists("https://sub.example.com/docs/start", &page()));
    }

    #[test]
    fn ports_match_their_own() {
        let mut at = page();
        at.port = Some(8443);
        assert!(lists("https://sub.example.com:8443/*", &at));
        assert!(!lists("https://sub.example.com:9443/*", &at));
        assert!(lists("https://sub.example.com/*", &at)); // portless matches any
        at.port = Some(443);
        assert!(!lists("https://sub.example.com:443/*", &at)); // default is omitted
    }

    #[test]
    fn allowed_refuses_the_wild_ones() {
        assert!(allowed("https://example.com/*"));
        assert!(allowed("*://*.example.com/*"));
        assert!(!allowed("*://*/*"));
        assert!(!allowed("https://*.com/*"));
        assert!(!allowed("ftp://example.com/*"));
        assert!(!allowed("https://google.com/*"));
        assert!(!allowed("https://mail.google.com/*"));
        assert!(allowed("https://notgoogle.com/*"));
        assert!(!allowed("https://example.com"));
    }

    #[test]
    fn pending_ids_are_the_listing_extensions() {
        let mut listings = std::collections::BTreeMap::new();
        listings.insert("aaa".to_string(), vec!["https://sub.example.com/*".to_string()]);
        listings.insert("bbb".to_string(), vec!["https://other.com/*".to_string()]);
        assert_eq!(pending_ids(&page(), &listings), ["aaa".to_string()].into_iter().collect());
    }
}
