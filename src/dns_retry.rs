//! Port of `DNSRetryPolicy` in `DNSRetry.swift`: whether a page that failed on
//! its lookup may be asked for again, and when.

/// The waits before each try, the first after one second.
pub const DELAYS: [u64; 3] = [1, 3, 8];

/// What the page says while it is trying again, and once it has stopped.
pub const TRYING: &str = "Couldn't find this site. Trying again\u{2026}";
pub const GAVE_UP: &str = "Couldn't find this site.\nCheck the address or your connection.";

/// WebKit's -1003 and -1006.
pub const CANNOT_FIND_HOST: i32 = -1003;
pub const DNS_LOOKUP_FAILED: i32 = -1006;

pub fn is_lookup_failure(code: i32) -> bool {
    code == CANNOT_FIND_HOST || code == DNS_LOOKUP_FAILED
}

/// The wait before the next try, when `done` have been made; None once they
/// are used up.
pub fn delay_after(done: usize) -> Option<u64> {
    DELAYS.get(done).copied()
}

/// A page's address, kept simple: its scheme and host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Url {
    pub scheme: String,
    pub host: String,
}

impl Url {
    pub fn new(scheme: &str, host: &str) -> Self {
        Url { scheme: scheme.to_string(), host: host.to_string() }
    }
}

/// Whether the page may be asked for again by itself. Only a plain GET or
/// HEAD of a web address, never a form sent. Not a one-word host. And not an
/// address typed without a scheme that you didn't pick, to a site you have
/// never been to: "gogle.cmo" is a typo, not a site that is down.
pub fn may_retry(url: &Url, method: Option<&str>, form: bool, guessed: bool, known: bool) -> bool {
    if !(url.scheme.eq_ignore_ascii_case("http") || url.scheme.eq_ignore_ascii_case("https")) {
        return false;
    }
    let labels = url.host.split('.').filter(|l| !l.is_empty()).count();
    if labels < 2 {
        return false;
    }
    let method = method.unwrap_or("GET").to_uppercase();
    if !(method == "GET" || method == "HEAD") || form {
        return false;
    }
    !guessed || known
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_failures_are_the_two_codes() {
        assert!(is_lookup_failure(-1003));
        assert!(is_lookup_failure(-1006));
        assert!(!is_lookup_failure(-1009));
    }

    #[test]
    fn delays_run_out() {
        assert_eq!(delay_after(0), Some(1));
        assert_eq!(delay_after(1), Some(3));
        assert_eq!(delay_after(2), Some(8));
        assert_eq!(delay_after(3), None);
    }

    #[test]
    fn a_plain_get_to_a_dotted_host_may_retry() {
        let url = Url::new("https", "example.com");
        assert!(may_retry(&url, None, false, false, false));
        assert!(may_retry(&url, Some("HEAD"), false, false, false));
    }

    #[test]
    fn forms_posts_and_other_schemes_may_not() {
        let url = Url::new("https", "example.com");
        assert!(!may_retry(&url, Some("POST"), false, false, false));
        assert!(!may_retry(&url, Some("GET"), true, false, false));
        assert!(!may_retry(&Url::new("file", "example.com"), None, false, false, false));
        assert!(!may_retry(&Url::new("https", "localhost"), None, false, false, false));
    }

    #[test]
    fn a_guessed_address_retries_only_for_a_known_site() {
        let url = Url::new("https", "gogle.cmo");
        assert!(!may_retry(&url, None, false, true, false));
        assert!(may_retry(&url, None, false, true, true));
        assert!(may_retry(&url, None, false, false, false));
    }
}
