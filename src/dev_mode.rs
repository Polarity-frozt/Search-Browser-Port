//! Port of the site rules in `DevMode.swift`: Developer Mode, site by site.

use std::collections::BTreeMap;

/// The host as kept: lowercased, without IPv6's brackets, for an http or
/// https address only.
pub fn host_of(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    let scheme = scheme.to_lowercase();
    if !(scheme == "http" || scheme == "https") {
        return None;
    }
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit_once('@').map(|(_, h)| h).unwrap_or(authority);
    let host = if host.starts_with('[') {
        &host[..host.find(']').map(|i| i + 1).unwrap_or(host.len())]
    } else {
        host.split(':').next().unwrap_or(host)
    };
    let host = host.to_lowercase();
    let host = host.trim_start_matches('[').trim_end_matches(']').to_string();
    if host.is_empty() {
        None
    } else {
        Some(host)
    }
}

/// A name or address that only ever means this PC, or one a developer gave a
/// site of their own: localhost and its subdomains, the loopback addresses,
/// and .test, which is never a real site.
pub fn is_local(host: &str) -> bool {
    let mut host = host.to_lowercase();
    if host.starts_with('[') && host.ends_with(']') {
        host = host[1..host.len() - 1].to_string();
    }
    if host.ends_with('.') {
        host.pop();
    }
    if host == "localhost" || host == "::1" || host == "0.0.0.0" {
        return true;
    }
    if host.ends_with(".localhost") || host.ends_with(".test") {
        return true;
    }
    // 127.0.0.0/8, written out in full.
    let parts: Vec<&str> = host.split('.').collect();
    parts.len() == 4
        && parts[0] == "127"
        && parts.iter().all(|p| !p.is_empty() && p.len() <= 3 && p.chars().all(|c| c.is_ascii()) && p.parse::<u8>().is_ok())
}

/// Whether the page at `url` is in Developer Mode: a site's own choice first,
/// then the local default.
pub fn is_on(
    url: &str,
    shy: bool,
    sites: &BTreeMap<String, bool>,
    shy_sites: &BTreeMap<String, bool>,
    local: bool,
) -> bool {
    let Some(host) = host_of(url) else { return false };
    if shy {
        if let Some(chosen) = shy_sites.get(&host) {
            return *chosen;
        }
    }
    if let Some(chosen) = sites.get(&host) {
        return *chosen;
    }
    local && is_local(&host)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosts_are_lowered_and_unbracketed() {
        assert_eq!(host_of("https://Example.COM/x"), Some("example.com".into()));
        assert_eq!(host_of("http://[::1]:3000/"), Some("::1".into()));
        assert_eq!(host_of("file:///C:/x"), None);
    }

    #[test]
    fn local_names_and_addresses() {
        for host in ["localhost", "app.localhost", "x.test", "127.0.0.1", "127.1.2.3", "::1", "0.0.0.0"] {
            assert!(is_local(host), "{}", host);
        }
        for host in ["example.com", "127.0.0.300", "10.0.0.1", "localhost.example.com"] {
            assert!(!is_local(host), "{}", host);
        }
    }

    #[test]
    fn site_choices_come_before_the_local_default() {
        let mut sites = BTreeMap::new();
        sites.insert("example.com".to_string(), true);
        assert!(is_on("https://example.com/", false, &sites, &BTreeMap::new(), false));
        assert!(is_on("http://localhost/", false, &BTreeMap::new(), &BTreeMap::new(), true));
        assert!(!is_on("https://example.com/", false, &BTreeMap::new(), &BTreeMap::new(), false));
    }

    #[test]
    fn a_private_tabs_choice_is_its_own() {
        let mut shy_sites = BTreeMap::new();
        shy_sites.insert("example.com".to_string(), true);
        assert!(is_on("https://example.com/", true, &BTreeMap::new(), &shy_sites, false));
        assert!(!is_on("https://example.com/", false, &BTreeMap::new(), &shy_sites, false));
    }
}
