//! Port of the portable rules in `Vault.swift`: where a password belongs and
//! how a site is read from what was typed.
//!
//! The keychain itself is macOS Security.framework; on Windows the equivalent
//! would be the Credential Manager. The rules are the original's.

use crate::registrable;

/// The host a kept login or an address names: https assumed when no scheme
/// is written, www dropped, and nothing for anything but a website (an
/// Android app's login in an export names a package, not a domain).
pub fn host_of(text: &str) -> String {
    let mut value = text.trim().to_string();
    if !value.contains("://") {
        value = format!("https://{}", value);
    }
    let Some((scheme, rest)) = value.split_once("://") else { return String::new() };
    let scheme = scheme.to_lowercase();
    if !(scheme == "http" || scheme == "https") {
        return String::new();
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = authority.rsplit_once('@').map(|(_, h)| h).unwrap_or(authority);
    let host = host.split(':').next().unwrap_or("").to_lowercase();
    let host = host.trim_matches(|c| c == '[' || c == ']');
    host.strip_prefix("www.").unwrap_or(host).to_string()
}

/// An item's identity in a list: the site, the account, and the realm of an
/// HTTP sign-in.
pub fn id(host: &str, user: &str, http_id: Option<&str>) -> String {
    let mut out = format!("{}\u{1}{}", host, user);
    if let Some(http) = http_id {
        out.push('\u{1}');
        out.push_str(http);
    }
    out
}

/// Whether an account kept for `server` is offered on `host`: the same host,
/// or with `wide`, another host of the same site.
pub fn belongs(
    server: &str,
    host: &str,
    wide: bool,
    domain: Option<&str>,
    is_suffix: &dyn Fn(&str) -> bool,
) -> bool {
    if server == host {
        return true;
    }
    if !wide {
        return false;
    }
    let wanted = match domain {
        Some(domain) => domain.to_string(),
        None => registrable::domain_of(host, Some(is_suffix)),
    };
    registrable::domain_of(server, Some(is_suffix)) == wanted
}

/// The site behind a host: example.com for www.example.com and
/// accounts.example.com; bbc.co.uk stays bbc.co.uk.
pub fn registrable(host: &str, is_suffix: &dyn Fn(&str) -> bool) -> String {
    registrable::domain_of(host, Some(is_suffix))
}

/// Whether two passwords are the same one, as a site sees them: scalar for
/// scalar. Swift's == takes accented forms for one; Rust's == already
/// compares scalars, so this is the original's rule written out.
pub fn same(one: &str, other: &str) -> bool {
    one.chars().eq(other.chars())
}

/// A site that asked not to be asked again.
pub fn is_never(never: &std::collections::BTreeSet<String>, host: &str, is_suffix: &dyn Fn(&str) -> bool) -> bool {
    never.contains(host) || never.contains(&registrable(host, is_suffix))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn suffix(s: &str) -> bool {
        matches!(s, "com" | "org" | "uk" | "co.uk")
    }

    #[test]
    fn hosts_are_read_from_addresses() {
        assert_eq!(host_of("https://www.Example.com/x"), "example.com");
        assert_eq!(host_of("example.com/login"), "example.com");
        assert_eq!(host_of("http://user:pw@sub.example.com:8080/"), "sub.example.com");
        assert_eq!(host_of("android://x@com.vendor.app/"), "");
        assert_eq!(host_of("ftp://example.com/"), "");
    }

    #[test]
    fn an_account_belongs_to_its_host_or_its_site() {
        assert!(belongs("example.com", "example.com", true, None, &suffix));
        assert!(belongs("accounts.example.com", "example.com", true, None, &suffix));
        assert!(!belongs("other.com", "example.com", true, None, &suffix));
        assert!(!belongs("accounts.example.com", "example.com", false, None, &suffix));
        assert!(belongs("a.example.co.uk", "b.example.co.uk", true, None, &suffix));
    }

    #[test]
    fn ids_name_site_account_and_http_realm() {
        assert_eq!(id("a.com", "me", None), "a.com\u{1}me");
        assert_eq!(id("a.com", "me", Some("r1")), "a.com\u{1}me\u{1}r1");
        assert_eq!(id("a.com", "", None), "a.com\u{1}");
    }

    #[test]
    fn passwords_are_compared_scalar_for_scalar() {
        assert!(same("abc", "abc"));
        assert!(!same("é", "e\u{301}")); // the exact bytes matter, as to a site
    }

    #[test]
    fn never_covers_the_site_too() {
        let never: BTreeSet<String> = ["example.com".to_string()].into_iter().collect();
        assert!(is_never(&never, "login.example.com", &suffix));
        assert!(is_never(&never, "example.com", &suffix));
        assert!(!is_never(&never, "other.com", &suffix));
    }
}
