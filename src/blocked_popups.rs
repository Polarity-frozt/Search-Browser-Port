//! Port of the rules in `BlockedPopups.swift`: a window a page asked for and
//! didn't get. The sign, its menu and the views are UI files.

use crate::registrable;

/// How many a tab keeps, newest last.
pub const KEPT: usize = 5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockedPopup {
    pub url: Option<String>,
}

/// The address a refused window may be opened at from the sign: a web page,
/// nothing else. javascript:, data:, blob:, file: and about: are never opened.
pub fn openable(url: Option<&str>) -> Option<String> {
    let url = url?;
    let (scheme, rest) = url.split_once("://")?;
    let scheme = scheme.to_lowercase();
    if !(scheme == "http" || scheme == "https") {
        return None;
    }
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    if host.is_empty() {
        None
    } else {
        Some(url.to_string())
    }
}

/// The site a page is on, for the allow list: its registrable domain, for
/// web pages only.
pub fn site(scheme: &str, host: &str, is_suffix: &dyn Fn(&str) -> bool) -> Option<String> {
    let host = host.to_lowercase();
    let host = host.trim_matches(|c| c == '[' || c == ']' || c == '.');
    if !(scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")) || host.is_empty() {
        return None;
    }
    Some(registrable::domain_of(host, Some(is_suffix)))
}

/// Whether a window asked for with no click just before opens anyway: the
/// tab's page is on an allowed site, and the frame asking is that page or a
/// frame of the same site.
pub fn allows(
    sites: &std::collections::BTreeSet<String>,
    top: Option<(&str, &str)>,
    frame_scheme: &str,
    frame_host: &str,
    is_suffix: &dyn Fn(&str) -> bool,
) -> bool {
    let Some((top_scheme, top_host)) = top else { return false };
    let Some(top_site) = site(top_scheme, top_host, is_suffix) else { return false };
    if !sites.contains(&top_site) {
        return false;
    }
    site(frame_scheme, frame_host, is_suffix) == Some(top_site)
}

/// A refused window joins the list: once per address, the oldest going past
/// the cap. None when nothing changed.
pub fn noting(url: Option<&str>, list: &[BlockedPopup]) -> Option<Vec<BlockedPopup>> {
    let url = url.filter(|u| !u.is_empty()).map(str::to_string);
    if list.iter().any(|p| p.url == url) {
        return None;
    }
    let mut next: Vec<BlockedPopup> = list.to_vec();
    next.push(BlockedPopup { url });
    while next.len() > KEPT {
        next.remove(0);
    }
    Some(next)
}

/// The address as the menu shows it: the host without www, then the path.
pub fn label(url: &str) -> String {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    let (authority, tail) = match rest.find('/') {
        Some(at) => (&rest[..at], &rest[at..]),
        None => (rest, ""),
    };
    let host = authority.split(':').next().unwrap_or(authority);
    let host = host.strip_prefix("www.").unwrap_or(host);
    let mut path = tail.to_string();
    if path == "/" {
        path.clear();
    }
    format!("{}{}", host, path).chars().take(300).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn suffix(s: &str) -> bool {
        matches!(s, "com" | "org" | "uk" | "co.uk")
    }

    #[test]
    fn only_web_pages_are_openable() {
        assert_eq!(openable(Some("https://x.example/a")), Some("https://x.example/a".into()));
        assert_eq!(openable(Some("about:blank")), None);
        assert_eq!(openable(Some("javascript:alert(1)")), None);
        assert_eq!(openable(Some("blob:https://x.example/1")), None);
        assert_eq!(openable(Some("https://")), None);
        assert_eq!(openable(None), None);
    }

    #[test]
    fn sites_are_registrable_domains() {
        assert_eq!(site("https", "app.hark.com", &suffix), Some("hark.com".into()));
        assert_eq!(site("http", "localhost", &suffix), Some("localhost".into()));
        assert_eq!(site("file", "x", &suffix), None);
        assert_eq!(site("https", "", &suffix), None);
    }

    #[test]
    fn allowed_sites_open_without_a_click() {
        let sites: BTreeSet<String> = ["hark.com".to_string()].into_iter().collect();
        assert!(allows(&sites, Some(("https", "app.hark.com")), "https", "hark.com", &suffix));
        assert!(allows(&sites, Some(("https", "app.hark.com")), "https", "api.hark.com", &suffix));
        assert!(!allows(&sites, Some(("https", "app.hark.com")), "https", "ads.example", &suffix));
        assert!(!allows(&sites, Some(("https", "other.com")), "https", "other.com", &suffix));
        assert!(!allows(&BTreeSet::new(), Some(("https", "app.hark.com")), "https", "hark.com", &suffix));
    }

    #[test]
    fn noting_dedupes_and_caps() {
        assert_eq!(noting(Some("https://a/"), &[]), Some(vec![BlockedPopup { url: Some("https://a/".into()) }]));
        let list = vec![BlockedPopup { url: Some("https://a/".into()) }];
        assert_eq!(noting(Some("https://a/"), &list), None);
        let mut many: Vec<BlockedPopup> = (0..KEPT).map(|i| BlockedPopup { url: Some(format!("https://{}/", i)) }).collect();
        many = noting(Some("https://new/"), &many).unwrap();
        assert_eq!(many.len(), KEPT);
        assert_eq!(many.last().unwrap().url.as_deref(), Some("https://new/"));
        assert!(!many.iter().any(|p| p.url.as_deref() == Some("https://0/")));
    }

    #[test]
    fn labels_drop_www_and_a_lone_slash() {
        assert_eq!(label("https://www.example.com/"), "example.com");
        assert_eq!(label("https://example.com/a/b?q=1"), "example.com/a/b?q=1");
        assert_eq!(label("https://sub.example.com:8443/x"), "sub.example.com/x");
    }
}
