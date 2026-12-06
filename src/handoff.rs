//! Port of the address rules in `Handoff.swift`: the page in front offered
//! to your other devices. The NSUserActivity window layer is not ported.

/// What macOS hands between devices.
pub const BROWSING_WEB: &str = "NSUserActivityTypeBrowsingWeb";

/// A page, kept simple: its scheme and host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Url {
    pub scheme: String,
    pub host: String,
}

impl Url {
    pub fn new(scheme: &str, host: &str) -> Self {
        Url { scheme: scheme.to_lowercase(), host: host.to_string() }
    }
}

fn web(url: &Url) -> bool {
    url.scheme == "http" || url.scheme == "https"
}

/// The page actually on screen, if it may be offered: a web address in a
/// tab that keeps something. Never a private tab, never a space signed out.
pub fn address(persistent: bool, shy: bool, signed_out_space: bool, committed: Option<&Url>) -> Option<Url> {
    if shy || !persistent || signed_out_space {
        return None;
    }
    let url = committed?;
    if web(url) {
        Some(url.clone())
    } else {
        None
    }
}

/// A page handed off from another device, if it may be opened: only an
/// http or https address with a host.
pub fn incoming(activity_type: &str, url: Option<&Url>) -> Option<Url> {
    let url = url?;
    if activity_type == BROWSING_WEB && web(url) && !url.host.is_empty() {
        Some(url.clone())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn https() -> Url {
        Url::new("https", "example.com")
    }

    #[test]
    fn address_needs_a_persistent_public_web_tab() {
        assert_eq!(address(true, false, false, Some(&https())), Some(https()));
        assert_eq!(address(true, true, false, Some(&https())), None);
        assert_eq!(address(false, false, false, Some(&https())), None);
        assert_eq!(address(true, false, true, Some(&https())), None);
        assert_eq!(address(true, false, false, None), None);
        assert_eq!(address(true, false, false, Some(&Url::new("file", ""))), None);
    }

    #[test]
    fn incoming_only_accepts_web_pages_with_hosts() {
        assert_eq!(incoming(BROWSING_WEB, Some(&https())), Some(https()));
        assert_eq!(incoming("other", Some(&https())), None);
        assert_eq!(incoming(BROWSING_WEB, Some(&Url::new("https", ""))), None);
        assert_eq!(incoming(BROWSING_WEB, Some(&Url::new("file", "x"))), None);
        assert_eq!(incoming(BROWSING_WEB, None), None);
    }
}
