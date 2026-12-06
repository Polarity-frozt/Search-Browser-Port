//! Port of `Registrable.swift`: the registrable domain of a host, given a
//! public-suffix test.

/// The registrable domain of `host` (Swift: `Registrable.domain(of:isSuffix:)`).
///
/// `is_suffix` decides whether a label sequence is a public suffix
/// ("com", "co.uk"). Addresses (IPv4/IPv6) are returned unchanged.
pub fn domain_of(host: &str, is_suffix: Option<&dyn Fn(&str) -> bool>) -> String {
    let name = host.to_lowercase();
    let name = name.trim_matches('.');
    let labels: Vec<&str> = name.split('.').collect();
    let address = name.contains(':')
        || labels.iter().all(|l| !l.is_empty() && l.chars().all(|c| c.is_ascii_digit()));
    let is_suffix = match is_suffix {
        Some(f) => f,
        None => return name.to_string(),
    };
    if address || labels.len() <= 1 || is_suffix(name) {
        return name.to_string();
    }
    for count in (1..labels.len()).rev() {
        let tail = labels[labels.len() - count..].join(".");
        if is_suffix(&tail) {
            return labels[labels.len() - count - 1..].join(".");
        }
    }
    name.to_string()
}

/// Whether two hosts are one site: the same host, or the same registrable
/// domain. Never for an address.
pub fn same_site(one: &str, other: &str, is_suffix: Option<&dyn Fn(&str) -> bool>) -> bool {
    let a = one.to_lowercase();
    let b = other.to_lowercase();
    if a == b {
        return true;
    }
    let left = domain_of(&a, is_suffix);
    left.contains('.') && left == domain_of(&b, is_suffix)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn suffix(s: &str) -> bool {
        matches!(s, "com" | "org" | "uk" | "co.uk" | "de")
    }

    #[test]
    fn strips_subdomains_to_registrable_domain() {
        assert_eq!(domain_of("www.example.com", Some(&suffix)), "example.com");
        assert_eq!(domain_of("a.b.example.co.uk", Some(&suffix)), "example.co.uk");
    }

    #[test]
    fn addresses_are_never_reduced() {
        assert_eq!(domain_of("192.168.1.1", Some(&suffix)), "192.168.1.1");
        assert_eq!(domain_of("[::1]", Some(&suffix)), "[::1]");
    }

    #[test]
    fn same_site_shares_registrable_domain() {
        assert!(same_site("idmsa.apple.com", "account.apple.com", Some(&suffix)));
        assert!(!same_site("apple.com", "example.com", Some(&suffix)));
        assert!(!same_site("192.168.1.1", "192.168.1.2", Some(&suffix)));
    }

    #[test]
    fn without_suffix_test_the_name_is_kept() {
        assert_eq!(domain_of("WWW.Example.COM.", None), "www.example.com");
    }
}
