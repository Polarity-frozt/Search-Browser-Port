//! Port of the portable rules in `Privacy.swift`: Global Privacy Control,
//! click-ID removal, and HTTPS first.
//!
//! The WebKit feature flags themselves have no wry equivalent and are
//! stubs; the decisions they gate are ported.

/// Whether Global Privacy Control is sent: the switch, or always in a
/// private tab.
pub fn send_gpc(on: bool, shy: bool) -> bool {
    on || shy
}

/// Whether click IDs are stripped: the switch, or always in a private tab.
pub fn strip_click_ids(on: bool, shy: bool) -> bool {
    on || shy
}

/// Whether HTTPS-first is offered (WebKit's policy is there from 15.2).
pub const HTTPS_FIRST_POSSIBLE: bool = true;

/// Whether a top-level address is left as asked: local addresses, where a
/// dev server rarely has HTTPS.
pub fn https_first_local(host: &str) -> bool {
    let host = host.to_lowercase();
    if host == "localhost" || host.ends_with(".localhost") || host.ends_with(".test") || crate::address::lan_name(&host) {
        return true;
    }
    // An IP address, v4 or v6: no certificate would name it.
    if host.contains(':') || host.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return true;
    }
    !host.contains('.')
}

/// Whether a navigation is upgraded to HTTPS first, with a quiet fallback.
pub fn https_first(on: bool, host: &str) -> bool {
    on && !https_first_local(host)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_tabs_always_have_both() {
        assert!(send_gpc(false, true));
        assert!(strip_click_ids(false, true));
        assert!(!send_gpc(false, false));
    }

    #[test]
    fn local_addresses_are_not_upgraded() {
        for host in ["localhost", "app.localhost", "x.test", "printer.local", "nas.lan", "192.168.1.1", "::1", "devbox"] {
            assert!(https_first_local(host), "{} should be local", host);
        }
        assert!(!https_first_local("example.com"));
    }

    #[test]
    fn upgrade_follows_the_switch_and_the_host() {
        assert!(https_first(true, "example.com"));
        assert!(!https_first(false, "example.com"));
        assert!(!https_first(true, "localhost"));
    }
}
